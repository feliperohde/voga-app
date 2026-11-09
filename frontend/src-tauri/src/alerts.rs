//! Alerts: what changed in the public money followed, raised once each (`alerts.key`) after every
//! collection turn (scheduler::turn): a new contract, a tender open for proposals, an aditivo, a
//! contract ending this week, a signal (indicators.rs) on a recent record. Only events of the last
//! ALERT_DAYS alert: the history a first collection brings stays on the pages, not in the
//! notifications. Their words are Portuguese (Android's notification is written outside the page).

use anyhow::Result;
use chrono::{Duration, NaiveDate, Utc};
use serde::Serialize;
use serde_json::Value;
use sqlx::types::Json;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::collect::official::brl;
use crate::indicators::{self, Signal};
use crate::state::AppState;

const ALERT_DAYS: i64 = 7;

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Alert {
    pub id: String,
    pub investigation_id: String,
    /// The investigation's name (the city).
    pub investigation: String,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub spending_id: Option<String>,
    pub created_at: String,
    pub seen_at: Option<String>,
}

async fn raise(pool: &SqlitePool, investigation_id: &str, key: &str, kind: &str, title: &str, body: &str, spending_id: Option<&str>) -> Result<()> {
    sqlx::query("INSERT OR IGNORE INTO alerts (id, investigation_id, key, kind, title, body, spending_id, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)")
        .bind(format!("alert-{}", Uuid::new_v4()))
        .bind(investigation_id)
        .bind(key)
        .bind(kind)
        .bind(title)
        .bind(body)
        .bind(spending_id)
        .bind(Utc::now().to_rfc3339())
        .execute(pool)
        .await?;
    Ok(())
}

/// dd/mm/yyyy, from the sources' ISO dates.
fn br(date: &str) -> String {
    NaiveDate::parse_from_str(date.get(..10).unwrap_or(date), "%Y-%m-%d").map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_else(|_| date.to_string())
}

/// A signal in words.
pub fn signal_title(s: &Signal) -> String {
    let v = s.value;
    match s.code {
        "low_discount" => format!("Licitação homologada com só {v:.1}% de desconto sobre o estimado"),
        "over_estimate" => format!("Licitação homologada {v:.0}% acima do estimado"),
        "value_increase" => format!("Contrato {v:.0}% acima do valor assinado (o limite da lei é 25%)"),
        "term_extended" => format!("Prazo do contrato esticado em {v:.0} dias"),
        "young_company" => format!("Empresa aberta {v:.0} dias antes de assinar o contrato"),
        "sanctioned_at_signing" => "Empresa em lista de sanções na data da assinatura".into(),
        "top_supplier" => format!("Um só fornecedor com {v:.0}% dos contratos do órgão no ano"),
        "direct_share" => format!("{v:.0}% das compras do órgão sem licitação (dispensa ou inexigibilidade)"),
        "shared_partner" => "Fornecedores do mesmo órgão com um sócio em comum".into(),
        "budget_behind" => format!("Só {v:.0}% do orçamento da área gasto até agora"),
        "budget_reshuffled" => format!("Orçamento da área mudou {v:+.0}% desde o inicial"),
        other => other.to_string(),
    }
}

#[derive(sqlx::FromRow)]
struct Recent {
    id: String,
    kind: String,
    reference: String,
    supplier: Option<String>,
    label: String,
    planned: Option<f64>,
    published_at: Option<String>,
    due_at: Option<String>,
    ends_at: Option<String>,
    data: Json<Value>,
}

/// Raises what is new in each investigation with records.
pub async fn sweep(pool: &SqlitePool) -> Result<()> {
    let today = Utc::now().date_naive();
    let since = (today - Duration::days(ALERT_DAYS)).format("%Y-%m-%d").to_string();
    let week = (today + Duration::days(ALERT_DAYS)).format("%Y-%m-%d").to_string();
    let now = today.format("%Y-%m-%d").to_string();
    let investigations: Vec<(String,)> = sqlx::query_as("SELECT DISTINCT investigation_id FROM spending").fetch_all(pool).await?;
    for (investigation,) in investigations {
        let recent: Vec<Recent> = sqlx::query_as(
            "SELECT id, kind, reference, supplier, label, planned, published_at, due_at, ends_at, data FROM spending
             WHERE investigation_id = ?1 AND kind IN ('contract', 'purchase')
               AND (published_at >= ?2 OR (kind = 'contract' AND ends_at BETWEEN ?3 AND ?4) OR json_type(data, '$.terms') = 'array')",
        )
        .bind(&investigation)
        .bind(&since)
        .bind(&now)
        .bind(&week)
        .fetch_all(pool)
        .await?;
        for r in &recent {
            let label: String = r.label.chars().take(140).collect();
            let fresh = r.published_at.as_deref().is_some_and(|d| d >= since.as_str());
            match r.kind.as_str() {
                "contract" if fresh => {
                    let title = format!("Novo contrato: {}", brl(r.planned.unwrap_or(0.0)));
                    let body = format!("{} · {label}", r.supplier.as_deref().unwrap_or("Pessoa física"));
                    raise(pool, &investigation, &format!("contract:{}", r.reference), "contract", &title, &body, Some(&r.id)).await?;
                }
                "purchase" if fresh && r.due_at.as_deref().is_some_and(|d| d >= now.as_str()) => {
                    let title = format!("Licitação aberta: {} estimados", brl(r.planned.unwrap_or(0.0)));
                    let body = format!("{label} · propostas até {}", br(r.due_at.as_deref().unwrap_or_default()));
                    raise(pool, &investigation, &format!("purchase:{}", r.reference), "purchase", &title, &body, Some(&r.id)).await?;
                }
                _ => {}
            }
            if r.kind != "contract" {
                continue;
            }
            if let Some(ends) = r.ends_at.as_deref().filter(|e| *e >= now.as_str() && *e <= week.as_str()) {
                let body = format!("{} · {label}", r.supplier.as_deref().unwrap_or("Pessoa física"));
                raise(pool, &investigation, &format!("ends:{}:{ends}", r.reference), "ending", &format!("Contrato termina em {}", br(ends)), &body, Some(&r.id)).await?;
            }
            for term in r.data.get("terms").and_then(Value::as_array).into_iter().flatten() {
                let Some(signed) = term.get("signed").and_then(Value::as_str).filter(|s| *s >= since.as_str()) else { continue };
                let added = term.get("added").and_then(Value::as_f64).unwrap_or(0.0);
                let days = term.get("days").and_then(Value::as_i64).unwrap_or(0);
                let mut what = Vec::new();
                if added != 0.0 {
                    what.push(format!("{}{}", if added > 0.0 { "+" } else { "−" }, brl(added.abs())));
                }
                if days > 0 {
                    what.push(format!("+{days} dias"));
                }
                let title = if what.is_empty() { "Novo termo no contrato".to_string() } else { format!("Aditivo: {}", what.join(" e ")) };
                let number = term.get("number").and_then(Value::as_str).unwrap_or(signed);
                raise(pool, &investigation, &format!("term:{}:{number}", r.reference), "term", &title, &label, Some(&r.id)).await?;
            }
        }
        for signal in indicators::signals(pool, &investigation).await? {
            if signal.date.as_deref().map_or(true, |d| d < since.as_str()) {
                continue;
            }
            let key = format!("signal:{}:{}", signal.code, signal.spending_ids.first().cloned().unwrap_or_default());
            raise(pool, &investigation, &key, "signal", &signal_title(&signal), &signal.subject, signal.spending_ids.first().map(String::as_str)).await?;
        }
    }
    Ok(())
}

const SELECT: &str = "SELECT a.id, a.investigation_id, i.name AS investigation, a.kind, a.title, a.body, a.spending_id, a.created_at, a.seen_at
                      FROM alerts a JOIN investigations i ON i.id = a.investigation_id";

/// The alerts not notified nor seen yet, marked notified (Android's background job shows them).
pub async fn take_unnotified(pool: &SqlitePool) -> Result<Vec<Alert>> {
    let alerts: Vec<Alert> = sqlx::query_as(&format!("{SELECT} WHERE a.notified_at IS NULL AND a.seen_at IS NULL ORDER BY a.created_at")).fetch_all(pool).await?;
    sqlx::query("UPDATE alerts SET notified_at = ? WHERE notified_at IS NULL").bind(Utc::now().to_rfc3339()).execute(pool).await?;
    Ok(alerts)
}

#[tauri::command]
pub async fn list_alerts(state: tauri::State<'_, AppState>, investigation_id: Option<String>) -> Result<Vec<Alert>, String> {
    sqlx::query_as(&format!("{SELECT} WHERE ?1 IS NULL OR a.investigation_id = ?1 ORDER BY a.created_at DESC LIMIT 200"))
        .bind(investigation_id)
        .fetch_all(state.db_manager.pool())
        .await
        .map_err(|e| e.to_string())
}

/// Marks alerts seen; no ids: all of them.
#[tauri::command]
pub async fn mark_alerts_seen(state: tauri::State<'_, AppState>, ids: Vec<String>) -> Result<(), String> {
    let now = Utc::now().to_rfc3339();
    let pool = state.db_manager.pool();
    let result = if ids.is_empty() {
        sqlx::query("UPDATE alerts SET seen_at = ?, notified_at = COALESCE(notified_at, ?) WHERE seen_at IS NULL").bind(&now).bind(&now).execute(pool).await
    } else {
        sqlx::query("UPDATE alerts SET seen_at = ?, notified_at = COALESCE(notified_at, ?) WHERE seen_at IS NULL AND id IN (SELECT value FROM json_each(?))")
            .bind(&now)
            .bind(&now)
            .bind(serde_json::to_string(&ids).unwrap_or_default())
            .execute(pool)
            .await
    };
    result.map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spending::{upsert, Record};
    use serde_json::json;

    #[tokio::test]
    async fn only_what_is_recent_alerts_and_only_once() {
        let options = sqlx::sqlite::SqliteConnectOptions::new().in_memory(true).foreign_keys(true);
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect_with(options).await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        sqlx::query("INSERT INTO investigations (id, name, kind, created_at) VALUES ('inv', 'Serra Alta (SP)', 'spending', '2026')").execute(&pool).await.unwrap();
        let day = |offset: i64| (Utc::now().date_naive() + Duration::days(offset)).format("%Y-%m-%d").to_string();
        let contract = |reference: &str, published: i64, ends: i64, terms: Value| Record {
            kind: "contract",
            reference: reference.into(),
            supplier: Some("Gráfica Aurora".into()),
            supplier_cnpj: Some("11222333000181".into()),
            label: "Impressão".into(),
            planned: Some(1000.0),
            actual: Some(1000.0),
            published_at: Some(day(published)),
            started_at: Some(day(published)),
            due_at: Some(day(ends)),
            ends_at: Some(day(ends)),
            url: "u".into(),
            data: json!({"terms": terms}),
            ..Default::default()
        };
        // Backfilled history: nothing
        upsert(&pool, "inv", None, &contract("old", -400, -100, json!([]))).await.unwrap();
        // New this week, ending in a year
        upsert(&pool, "inv", None, &contract("new", -2, 365, json!([]))).await.unwrap();
        // Old, ending in three days, with an aditivo signed yesterday
        upsert(&pool, "inv", None, &contract("ending", -300, 3, json!([{"number": "1", "signed": day(-1), "added": 250.0, "days": 30}]))).await.unwrap();
        sweep(&pool).await.unwrap();
        sweep(&pool).await.unwrap();
        let alerts: Vec<(String, String)> = sqlx::query_as("SELECT kind, title FROM alerts ORDER BY kind").fetch_all(&pool).await.unwrap();
        let kinds: Vec<&str> = alerts.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(kinds, ["contract", "ending", "term"], "{alerts:?}");
        assert!(alerts[2].1.contains("+R$ 250,00") && alerts[2].1.contains("+30 dias"), "{}", alerts[2].1);

        let first = take_unnotified(&pool).await.unwrap();
        assert_eq!((first.len(), first[0].investigation.as_str()), (3, "Serra Alta (SP)"));
        assert!(take_unnotified(&pool).await.unwrap().is_empty());
    }
}
