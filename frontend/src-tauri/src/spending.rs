//! Public money as records: purchases (licitações), contracts and budget lines, each with what
//! was planned and what happened, in value (`planned`/`actual`) and in time (`due_at`/`ends_at`).
//! The connectors write them (collect/official/pncp.rs, siconfi.rs); the city's pages read them.
//! Suppliers are also companies of the graph (`cnpj:`), for their Receita record and sanctions.

use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::types::Json;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::collect::{self, fold, official::bulk_file_named, scheduler};
use crate::graph::{entity, relate};
use crate::state::AppState;

type CommandResult<T> = Result<T, String>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// The biggest suppliers of each year drawn in the graph (ties to the city hall), besides the
/// ones the investigation already follows: the Map stays readable and the Receita is asked for
/// those only (enrich::due).
const TOP_SUPPLIERS: i64 = 20;
/// A contract's aditivos are read again when opened, at most once a day…
const TERMS_EVERY_HOURS: i64 = 24;
/// …and by the idle worker, for the biggest contracts in force, at most once a week each.
const TERMS_PER_STEP: i64 = 10;
const TERMS_IDLE_DAYS: i64 = 7;

/// A record as a connector reads it.
#[derive(Debug, Default, Clone)]
pub struct Record {
    /// purchase | contract | budget
    pub kind: &'static str,
    pub reference: String,
    pub parent: Option<String>,
    pub body_cnpj: Option<String>,
    pub body: Option<String>,
    /// Never a CPF: a person supplier keeps only the name.
    pub supplier_cnpj: Option<String>,
    pub supplier: Option<String>,
    pub label: String,
    pub modality: Option<String>,
    pub status: Option<String>,
    pub planned: Option<f64>,
    pub actual: Option<f64>,
    pub published_at: Option<String>,
    pub started_at: Option<String>,
    pub due_at: Option<String>,
    pub ends_at: Option<String>,
    pub url: String,
    pub data: Value,
}

/// Saves a record, or updates it. What its aditivos changed (`actual`, `ends_at`, read by
/// `refresh_terms`) stays until they are read again, and the first end published (`due_at`) is
/// kept: it is what the end now is compared with.
pub async fn upsert(pool: &SqlitePool, investigation_id: &str, source_id: Option<&str>, r: &Record) -> Result<()> {
    let data = if r.data.is_object() { r.data.clone() } else { json!({}) };
    sqlx::query(
        "INSERT INTO spending (id, investigation_id, source_id, kind, reference, parent, body_cnpj, body, supplier_cnpj, supplier, label, modality,
                               status, planned, actual, published_at, started_at, due_at, ends_at, url, data, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22)
         ON CONFLICT (investigation_id, kind, reference) DO UPDATE SET
            source_id = excluded.source_id, parent = excluded.parent, body_cnpj = excluded.body_cnpj, body = excluded.body,
            supplier_cnpj = excluded.supplier_cnpj, supplier = excluded.supplier, label = excluded.label, modality = excluded.modality,
            status = excluded.status, planned = excluded.planned,
            actual = CASE WHEN json_type(spending.data, '$.terms') IS NULL THEN excluded.actual ELSE spending.actual END,
            ends_at = CASE WHEN json_type(spending.data, '$.terms') IS NULL THEN excluded.ends_at ELSE spending.ends_at END,
            published_at = excluded.published_at, started_at = excluded.started_at, due_at = COALESCE(spending.due_at, excluded.due_at),
            url = excluded.url, data = json_patch(spending.data, excluded.data), updated_at = excluded.updated_at",
    )
    .bind(format!("sp-{}", Uuid::new_v4()))
    .bind(investigation_id)
    .bind(source_id)
    .bind(r.kind)
    .bind(&r.reference)
    .bind(&r.parent)
    .bind(&r.body_cnpj)
    .bind(&r.body)
    .bind(&r.supplier_cnpj)
    .bind(&r.supplier)
    .bind(&r.label)
    .bind(&r.modality)
    .bind(&r.status)
    .bind(r.planned)
    .bind(r.actual)
    .bind(&r.published_at)
    .bind(&r.started_at)
    .bind(&r.due_at)
    .bind(&r.ends_at)
    .bind(&r.url)
    .bind(data.to_string())
    .bind(Utc::now().to_rfc3339())
    .execute(pool)
    .await?;
    Ok(())
}

/// A city hall's suppliers in the graph: each one with a CNPJ is a company (its sanctions are
/// checked, enrich.rs), tied to the hall once a year with the year's sum (`CONTRACTED`
/// {valor, contratos}) when it is among the year's biggest or the investigation already follows
/// it. The ties hang from `document_id` (one of the source's documents), so forgetting the source
/// takes them along.
pub async fn link_suppliers(pool: &SqlitePool, investigation_id: &str, source_id: &str, hall: &str, document_id: &str) -> Result<()> {
    let rows: Vec<(String, String, String, f64, i64)> = sqlx::query_as(
        "SELECT supplier_cnpj, MAX(supplier), substr(COALESCE(json_extract(data, '$.signed'), started_at, published_at), 1, 4) AS year,
                SUM(COALESCE(actual, planned, 0.0)) AS total, COUNT(*)
         FROM spending WHERE source_id = ? AND kind = 'contract' AND supplier_cnpj IS NOT NULL
         GROUP BY supplier_cnpj, year ORDER BY year, total DESC",
    )
    .bind(source_id)
    .fetch_all(pool)
    .await?;
    let mut rank = 0;
    let mut current_year = String::new();
    for (cnpj, name, year, total, count) in rows {
        if year != current_year {
            current_year = year.clone();
            rank = 0;
        }
        rank += 1;
        let company = entity(pool, investigation_id, "organization", &format!("cnpj:{cnpj}"), &name, json!({"cnpj": cnpj}), None).await?;
        let followed: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM relations WHERE (from_id = ?1 OR to_id = ?1) AND label != 'CONTRACTED'").bind(&company).fetch_one(pool).await?;
        if rank <= TOP_SUPPLIERS || followed.0 > 0 {
            relate(pool, investigation_id, hall, &company, "CONTRACTED", &format!("{year}-01-01"), json!({"valor": total, "contratos": count}), Some(document_id)).await?;
        }
    }
    Ok(())
}

/// A record as the pages show it.
#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Spending {
    pub id: String,
    pub investigation_id: String,
    pub kind: String,
    pub reference: String,
    pub parent: Option<String>,
    pub body_cnpj: Option<String>,
    pub body: Option<String>,
    pub supplier_cnpj: Option<String>,
    pub supplier: Option<String>,
    pub label: String,
    pub modality: Option<String>,
    pub status: Option<String>,
    pub planned: Option<f64>,
    pub actual: Option<f64>,
    pub published_at: Option<String>,
    pub started_at: Option<String>,
    pub due_at: Option<String>,
    pub ends_at: Option<String>,
    pub url: String,
    pub data: Json<Value>,
}

const SELECT: &str = "SELECT id, investigation_id, kind, reference, parent, body_cnpj, body, supplier_cnpj, supplier, label, modality, status,
                             planned, actual, published_at, started_at, due_at, ends_at, url, data FROM spending";

#[derive(Debug, Default, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Totals {
    pub count: i64,
    pub planned: f64,
    pub actual: f64,
    /// Records with an `actual` (purchases awarded), and what they had planned.
    pub settled: i64,
    pub settled_planned: f64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Supplier {
    pub cnpj: String,
    pub name: String,
    pub total: f64,
    pub contracts: i64,
    /// Entries in the sanction lists (enrich.rs); None: not checked yet.
    pub sanctions: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub contracts: Totals,
    pub purchases: Totals,
    /// The budget by função, newest year first.
    pub budget: Vec<Spending>,
    pub suppliers: Vec<Supplier>,
    /// What deserves a closer look (indicators.rs), the most recent first.
    pub signals: Vec<crate::indicators::Signal>,
}

async fn totals(pool: &SqlitePool, investigation_id: &str, kind: &str) -> Result<Totals> {
    Ok(sqlx::query_as(
        "SELECT COUNT(*) AS count, COALESCE(SUM(planned), 0.0) AS planned, COALESCE(SUM(COALESCE(actual, 0.0)), 0.0) AS actual,
                COUNT(actual) AS settled, COALESCE(SUM(CASE WHEN actual IS NOT NULL THEN planned END), 0.0) AS settled_planned
         FROM spending WHERE investigation_id = ? AND kind = ?",
    )
    .bind(investigation_id)
    .bind(kind)
    .fetch_one(pool)
    .await?)
}

pub async fn overview(pool: &SqlitePool, investigation_id: &str) -> Result<Overview> {
    let budget = sqlx::query_as(&format!("{SELECT} WHERE investigation_id = ? AND kind = 'budget' ORDER BY started_at DESC, planned DESC"))
        .bind(investigation_id)
        .fetch_all(pool)
        .await?;
    let suppliers = sqlx::query_as(
        "SELECT s.supplier_cnpj AS cnpj, MAX(s.supplier) AS name, SUM(COALESCE(s.actual, s.planned, 0.0)) AS total, COUNT(*) AS contracts,
                (SELECT json_array_length(e.attrs, '$.sanctions') FROM entities e WHERE e.investigation_id = s.investigation_id AND e.key = 'cnpj:' || s.supplier_cnpj) AS sanctions
         FROM spending s WHERE s.investigation_id = ? AND s.kind = 'contract' AND s.supplier_cnpj IS NOT NULL
         GROUP BY s.supplier_cnpj ORDER BY total DESC LIMIT 10",
    )
    .bind(investigation_id)
    .fetch_all(pool)
    .await?;
    Ok(Overview {
        contracts: totals(pool, investigation_id, "contract").await?,
        purchases: totals(pool, investigation_id, "purchase").await?,
        budget,
        suppliers,
        signals: crate::indicators::signals(pool, investigation_id).await?,
    })
}

pub async fn list(pool: &SqlitePool, investigation_id: &str, kind: &str, query: Option<&str>, supplier: Option<&str>, offset: i64, limit: i64) -> Result<Vec<Spending>> {
    let like = query.map(str::trim).filter(|q| !q.is_empty()).map(|q| format!("%{q}%"));
    Ok(sqlx::query_as(&format!(
        "{SELECT} WHERE investigation_id = ?1 AND kind = ?2
           AND (?3 IS NULL OR label LIKE ?3 OR supplier LIKE ?3 OR body LIKE ?3 OR supplier_cnpj = replace(replace(replace(?4, '.', ''), '/', ''), '-', ''))
           AND (?5 IS NULL OR supplier_cnpj = ?5)
         ORDER BY COALESCE(published_at, started_at) DESC, planned DESC LIMIT ?6 OFFSET ?7"
    ))
    .bind(investigation_id)
    .bind(kind)
    .bind(&like)
    .bind(query.unwrap_or_default().trim())
    .bind(supplier)
    .bind(limit.clamp(1, 200))
    .bind(offset.max(0))
    .fetch_all(pool)
    .await?)
}

/// A record opened: with its purchase or its contracts, and the supplier's public data.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Detail {
    pub record: Spending,
    pub purchase: Option<Spending>,
    pub contracts: Vec<Spending>,
    /// The supplier's `cnpj:` entity attrs (Receita record, sanctions), when there is one.
    pub supplier: Option<Value>,
    /// The signals this record is part of.
    pub signals: Vec<crate::indicators::Signal>,
}

/// A contract's termos (aditivos, apostilamentos…) read again when more than a day old: the end
/// and the value now come from them.
async fn refresh_terms(pool: &SqlitePool, record: &Spending) -> Result<()> {
    let read_at = record.data.get("termsAt").and_then(Value::as_str).and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok());
    if read_at.is_some_and(|t| Utc::now().signed_duration_since(t) < chrono::Duration::hours(TERMS_EVERY_HOURS)) {
        return Ok(());
    }
    let terms = collect::official::pncp::terms(&record.reference).await?;
    let added: f64 = terms.iter().filter_map(|t| t.get("added").and_then(Value::as_f64)).sum();
    let end = terms.iter().filter_map(|t| t.get("ends").and_then(Value::as_str)).max().map(str::to_string);
    let actual = record.planned.map(|planned| planned + added);
    sqlx::query("UPDATE spending SET data = json_patch(data, ?), actual = COALESCE(?, actual), ends_at = COALESCE(?, ends_at, due_at) WHERE id = ?")
        .bind(json!({"terms": terms, "termsAt": Utc::now().to_rfc3339()}).to_string())
        .bind(actual)
        .bind(end)
        .bind(&record.id)
        .execute(pool)
        .await?;
    Ok(())
}

/// The worker's turn when idle (scheduler.rs): the termos of the biggest contracts still in force,
/// so their aditivos become alerts without anyone opening them.
pub async fn terms_step(pool: &SqlitePool) {
    let week_ago = (Utc::now() - chrono::Duration::days(TERMS_IDLE_DAYS)).to_rfc3339();
    let due: Vec<Spending> = match sqlx::query_as(&format!(
        "{SELECT} WHERE kind = 'contract' AND ends_at >= date('now', '-30 days')
           AND (json_extract(data, '$.termsAt') IS NULL OR json_extract(data, '$.termsAt') < ?) ORDER BY planned DESC LIMIT ?"
    ))
    .bind(week_ago)
    .bind(TERMS_PER_STEP)
    .fetch_all(pool)
    .await
    {
        Ok(due) => due,
        Err(e) => return log::warn!("Spending: termos: {e}"),
    };
    for record in due {
        if collect::scheduler::past_deadline() {
            break;
        }
        // Offline or the PNCP down: a later turn
        if let Err(e) = refresh_terms(pool, &record).await {
            log::warn!("Spending: the termos of {} failed: {e}", record.reference);
            break;
        }
    }
}

pub async fn detail(pool: &SqlitePool, id: &str) -> Result<Detail> {
    let one = format!("{SELECT} WHERE id = ?");
    let get = || sqlx::query_as::<_, Spending>(&one).bind(id).fetch_one(pool);
    let mut record = get().await?;
    if record.kind == "contract" {
        // Offline or the PNCP down: the record as it was
        match refresh_terms(pool, &record).await {
            Ok(()) => record = get().await?,
            Err(e) => log::warn!("Spending: the termos of {} failed: {e}", record.reference),
        }
    }
    let purchase = match &record.parent {
        Some(parent) => sqlx::query_as(&format!("{SELECT} WHERE investigation_id = ? AND kind = 'purchase' AND reference = ?"))
            .bind(&record.investigation_id)
            .bind(parent)
            .fetch_optional(pool)
            .await?,
        None => None,
    };
    let contracts = if record.kind == "purchase" {
        sqlx::query_as(&format!("{SELECT} WHERE investigation_id = ? AND kind = 'contract' AND parent = ? ORDER BY started_at"))
            .bind(&record.investigation_id)
            .bind(&record.reference)
            .fetch_all(pool)
            .await?
    } else {
        Vec::new()
    };
    let supplier = match &record.supplier_cnpj {
        Some(cnpj) => sqlx::query_as::<_, (Json<Value>,)>("SELECT attrs FROM entities WHERE investigation_id = ? AND key = ?")
            .bind(&record.investigation_id)
            .bind(format!("cnpj:{cnpj}"))
            .fetch_optional(pool)
            .await?
            .map(|(attrs,)| attrs.0),
        None => None,
    };
    let signals = crate::indicators::signals(pool, &record.investigation_id).await?.into_iter().filter(|s| s.spending_ids.contains(&record.id)).collect();
    Ok(Detail { record, purchase, contracts, supplier, signals })
}

// ===== Following a city =====

/// A city (or state) in the Tesouro's list of entes, to follow.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    pub ibge: String,
    pub name: String,
    pub uf: String,
    pub cnpj: Option<String>,
    pub population: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct Entes {
    items: Vec<Ente>,
}

#[derive(Debug, Deserialize)]
struct Ente {
    cod_ibge: i64,
    ente: String,
    /// None for the Union
    uf: Option<String>,
    esfera: String,
    populacao: Option<i64>,
    cnpj: Option<String>,
}

/// The cities whose names have every word typed, the exact name first, then the most populous.
fn matching(entes: Vec<Ente>, query: &str) -> Vec<Place> {
    let wanted = fold(query);
    let words: Vec<&str> = wanted.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(bool, Place)> = entes
        .into_iter()
        .filter(|e| e.esfera == "M")
        .filter_map(|e| {
            let uf = e.uf.clone()?;
            let name = fold(&e.ente);
            words.iter().all(|w| name.split_whitespace().any(|n| n.starts_with(w))).then(|| {
                let place = Place { ibge: e.cod_ibge.to_string(), name: e.ente.trim().to_string(), uf, cnpj: e.cnpj.filter(|c| !c.is_empty()), population: e.populacao };
                (name == wanted, place)
            })
        })
        .collect();
    found.sort_by(|(a_exact, a), (b_exact, b)| b_exact.cmp(a_exact).then(b.population.cmp(&a.population)));
    found.into_iter().map(|(_, place)| place).take(15).collect()
}

const ENTES: &str = "https://apidatalake.tesouro.gov.br/ords/siconfi/tt/entes";

pub async fn find_cities(pool: &SqlitePool, app_data_dir: &std::path::Path, query: &str) -> Result<Vec<Place>> {
    let path = bulk_file_named(pool, app_data_dir, ENTES, "siconfi-entes.json", false).await?;
    let entes: Entes = serde_json::from_slice(&std::fs::read(path)?)?;
    Ok(matching(entes.items, query))
}

/// Starts following a city's public money: an investigation of kind `spending`, the city as its
/// target and its sources (the city hall in the PNCP, the budget in the SICONFI). A city already
/// followed opens the investigation there.
pub async fn follow_city(pool: &SqlitePool, place: &Place) -> Result<String> {
    let known: Option<(String,)> = sqlx::query_as(
        "SELECT s.investigation_id FROM sources s JOIN investigations i ON i.id = s.investigation_id
         WHERE i.kind = 'spending' AND s.kind = ?1 AND s.url = ?2 LIMIT 1",
    )
    .bind(collect::official::siconfi::KIND)
    .bind(&place.ibge)
    .fetch_optional(pool)
    .await?;
    if let Some((id,)) = known {
        return Ok(id);
    }
    let now = Utc::now().to_rfc3339();
    let investigation = format!("inv-{}", Uuid::new_v4());
    let mut tx = pool.begin().await?;
    sqlx::query("INSERT INTO investigations (id, name, description, kind, created_at) VALUES (?, ?, '', 'spending', ?)")
        .bind(&investigation)
        .bind(format!("{} ({})", place.name, place.uf))
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    let target = format!("target-{}", Uuid::new_v4());
    sqlx::query("INSERT INTO targets (id, investigation_id, kind, name, aliases, external_ids, created_at) VALUES (?, ?, 'organization', ?, '[]', ?, ?)")
        .bind(&target)
        .bind(&investigation)
        .bind(&place.name)
        .bind(json!({"ibge": place.ibge, "cnpj": place.cnpj}).to_string())
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    let sources = [
        (collect::official::pncp::KIND, format!("Prefeitura de {} · PNCP · licitações e contratos", place.name), 60),
        (collect::official::siconfi::KIND, format!("{} · SICONFI · orçamento por função", place.name), 1440),
    ];
    for (kind, title, every) in sources {
        sqlx::query(
            "INSERT INTO sources (id, investigation_id, target_id, kind, url, title, every_minutes, next_run_at, origin, follow_links, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'target', 0, ?)",
        )
        .bind(format!("src-{}", Uuid::new_v4()))
        .bind(&investigation)
        .bind(&target)
        .bind(kind)
        .bind(&place.ibge)
        .bind(title)
        .bind(every)
        .bind(collect::schedule_time(Utc::now()))
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    scheduler::wake();
    Ok(investigation)
}

// ===== Commands =====

#[tauri::command]
pub async fn find_spending<R: tauri::Runtime>(app: tauri::AppHandle<R>, state: tauri::State<'_, AppState>, query: String) -> CommandResult<Vec<Place>> {
    use tauri::Manager;
    let dir = app.path().app_data_dir().map_err(err)?;
    find_cities(state.db_manager.pool(), &dir, &query).await.map_err(err)
}

/// Returns the investigation's id.
#[tauri::command]
pub async fn follow_spending(state: tauri::State<'_, AppState>, place: Place) -> CommandResult<String> {
    follow_city(state.db_manager.pool(), &place).await.map_err(err)
}

#[tauri::command]
pub async fn spending_overview(state: tauri::State<'_, AppState>, investigation_id: String) -> CommandResult<Overview> {
    overview(state.db_manager.pool(), &investigation_id).await.map_err(err)
}

#[tauri::command]
pub async fn list_spending(
    state: tauri::State<'_, AppState>,
    investigation_id: String,
    kind: String,
    query: Option<String>,
    supplier: Option<String>,
    offset: Option<i64>,
    limit: Option<i64>,
) -> CommandResult<Vec<Spending>> {
    list(state.db_manager.pool(), &investigation_id, &kind, query.as_deref(), supplier.as_deref(), offset.unwrap_or(0), limit.unwrap_or(50)).await.map_err(err)
}

#[tauri::command]
pub async fn get_spending(state: tauri::State<'_, AppState>, id: String) -> CommandResult<Detail> {
    detail(state.db_manager.pool(), &id).await.map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn pool() -> SqlitePool {
        let options = sqlx::sqlite::SqliteConnectOptions::new().in_memory(true).foreign_keys(true);
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect_with(options).await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        sqlx::query("INSERT INTO investigations (id, name, kind, created_at) VALUES ('inv', 'Serra Alta (SP)', 'spending', '2026')").execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO sources (id, investigation_id, kind, url, next_run_at, created_at) VALUES ('src', 'inv', 'pncp_prefeitura', '3550001', '2026', '2026')")
            .execute(&pool)
            .await
            .unwrap();
        pool
    }

    fn contract(reference: &str, cnpj: &str, signed: &str, value: f64) -> Record {
        Record {
            kind: "contract",
            reference: reference.into(),
            supplier_cnpj: Some(cnpj.into()),
            supplier: Some("Gráfica Aurora".into()),
            label: "Impressão".into(),
            planned: Some(value),
            actual: Some(value),
            started_at: Some(signed.into()),
            due_at: Some("2026-12-31".into()),
            ends_at: Some("2026-12-31".into()),
            url: "u".into(),
            data: json!({"signed": signed}),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn two_contracts_the_same_day_stay_two_and_sum_in_the_graph() {
        let pool = pool().await;
        upsert(&pool, "inv", Some("src"), &contract("A-2-1/2026", "11222333000181", "2026-03-02", 1000.0)).await.unwrap();
        upsert(&pool, "inv", Some("src"), &contract("A-2-2/2026", "11222333000181", "2026-03-02", 500.0)).await.unwrap();
        // Read again: the same row
        upsert(&pool, "inv", Some("src"), &contract("A-2-2/2026", "11222333000181", "2026-03-02", 500.0)).await.unwrap();
        let (rows,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM spending").fetch_one(&pool).await.unwrap();
        assert_eq!(rows, 2);

        let hall = entity(&pool, "inv", "organization", "prefeitura:3550001", "Prefeitura", json!({}), None).await.unwrap();
        let doc = collect::save_document(
            &pool,
            collect::NewDocument { investigation_id: "inv", source_id: Some("src"), url: "d", kind: "contract", title: "t", author: None, site: None, published_at: None, lang: None, text: "x", segments: None, note: None },
        )
        .await
        .unwrap()
        .unwrap();
        link_suppliers(&pool, "inv", "src", &hall, &doc).await.unwrap();
        let (date, props): (String, String) = sqlx::query_as("SELECT date, props FROM relations WHERE label = 'CONTRACTED'").fetch_one(&pool).await.unwrap();
        assert_eq!(date, "2026-01-01");
        let props: Value = serde_json::from_str(&props).unwrap();
        assert_eq!((props["valor"].as_f64(), props["contratos"].as_i64()), (Some(1500.0), Some(2)));
    }

    #[tokio::test]
    async fn what_the_aditivos_changed_survives_the_next_collection() {
        let pool = pool().await;
        upsert(&pool, "inv", Some("src"), &contract("A-2-1/2026", "11222333000181", "2026-03-02", 1000.0)).await.unwrap();
        // refresh_terms, without the network
        sqlx::query("UPDATE spending SET data = json_patch(data, ?), actual = 1250, ends_at = '2027-06-30'")
            .bind(json!({"terms": [{"added": 250.0, "ends": "2027-06-30"}]}).to_string())
            .execute(&pool)
            .await
            .unwrap();
        let mut again = contract("A-2-1/2026", "11222333000181", "2026-03-02", 1000.0);
        again.due_at = Some("2027-06-30".into());
        upsert(&pool, "inv", Some("src"), &again).await.unwrap();
        let (actual, due, ends): (f64, String, String) = sqlx::query_as("SELECT actual, due_at, ends_at FROM spending").fetch_one(&pool).await.unwrap();
        assert_eq!((actual, due.as_str(), ends.as_str()), (1250.0, "2026-12-31", "2027-06-30"));
    }

    #[test]
    fn cities_are_found_by_the_start_of_each_word() {
        let ente = |ibge, name: &str, uf: &str, esfera: &str, pop| Ente { cod_ibge: ibge, ente: name.into(), uf: Some(uf.into()), esfera: esfera.into(), populacao: Some(pop), cnpj: None };
        let entes = vec![
            ente(3550308, "São Paulo", "SP", "M", 11_000_000),
            ente(35, "São Paulo", "SP", "E", 44_000_000),
            ente(2513703, "São Paulo do Potengi", "RN", "M", 17_000),
            ente(3549904, "São José dos Campos", "SP", "M", 700_000),
        ];
        let found = matching(entes, "sao paulo");
        assert_eq!(found.iter().map(|p| p.ibge.as_str()).collect::<Vec<_>>(), ["3550308", "2513703"]);
        let ente = |ibge, name: &str| Ente { cod_ibge: ibge, ente: name.into(), uf: Some("SP".into()), esfera: "M".into(), populacao: None, cnpj: None };
        assert_eq!(matching(vec![ente(1, "São José dos Campos")], "jose camp").len(), 1);
        assert!(matching(vec![ente(1, "Campinas")], " ").is_empty());
    }
}
