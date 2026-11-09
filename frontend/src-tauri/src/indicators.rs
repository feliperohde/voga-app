//! Signals to check: formulas over a city's records (spending.rs) that point at what deserves a
//! closer look. Each says its value, the limit it crossed and the records behind it. None is an
//! accusation: differences have lawful reasons (a reajuste, a project changed, an emergency), and a
//! record missing from an API proves nothing. The page words each one (i18n `signal.<code>`).
//!
//! ponytail: the limits are constants, calibrated by hand on real cities; per-city tuning (or
//! percentiles of the state's cities) if they flag too much or too little.

use anyhow::Result;
use chrono::NaiveDate;
use serde::Serialize;
use serde_json::Value;
use sqlx::types::Json;
use sqlx::SqlitePool;
use std::collections::HashMap;

/// A tender awarded within 1% of its estimate: little competition, or an estimate made to fit.
const LOW_DISCOUNT: f64 = 0.01;
/// Lei 14.133, art. 125: a contract grows by at most 25% (50% for a reforma) through aditivos.
const VALUE_INCREASE: f64 = 0.25;
/// A contract running more than half again its original term.
const TERM_EXTENDED: f64 = 0.5;
/// A supplier opened less than this many days before signing.
const YOUNG_COMPANY_DAYS: i64 = 180;
/// One supplier with more than half of a body's contracts in a year…
const TOP_SUPPLIER_SHARE: f64 = 0.5;
/// …or direct contracting (dispensa, inexigibilidade) above this share of its tenders' value…
const DIRECT_SHARE: f64 = 0.3;
/// …counted only for bodies with this much a year and this many records (small bodies always concentrate).
const BODY_MIN_TOTAL: f64 = 500_000.0;
const BODY_MIN_RECORDS: usize = 5;
/// A função spending less than this fraction of the year's pace (half of the year gone, a quarter spent)…
const BUDGET_BEHIND: f64 = 0.5;
/// …or its dotação moved by this much from the initial budget…
const BUDGET_RESHUFFLED: f64 = 0.3;
/// …counted only for funções with at least this share of the year's budget.
const BUDGET_MIN_SHARE: f64 = 0.02;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Signal {
    /// low_discount | over_estimate | value_increase | term_extended | young_company |
    /// sanctioned_at_signing | top_supplier | direct_share | shared_partner | budget_behind | budget_reshuffled
    pub code: &'static str,
    /// What crossed the limit (a percentage, days…), and the limit.
    pub value: f64,
    pub threshold: f64,
    /// What it is about: an object, a supplier at a body in a year, a função…
    pub subject: String,
    pub spending_ids: Vec<String>,
    /// The newest record's publication: what is recent becomes an alert (alerts.rs).
    pub date: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
struct Row {
    id: String,
    kind: String,
    body_cnpj: Option<String>,
    body: Option<String>,
    supplier_cnpj: Option<String>,
    supplier: Option<String>,
    label: String,
    modality: Option<String>,
    planned: Option<f64>,
    actual: Option<f64>,
    published_at: Option<String>,
    started_at: Option<String>,
    due_at: Option<String>,
    ends_at: Option<String>,
    data: Json<Value>,
    /// The supplier's `cnpj:` entity attrs (Receita record, sanctions).
    company: Option<Json<Value>>,
}

/// A date as the sources write it: 2025-03-01, 2025-03-01T10:00:00 or 01/03/2025.
fn day(text: &str) -> Option<NaiveDate> {
    let text = text.trim();
    let text = text.get(..10)?;
    NaiveDate::parse_from_str(text, "%Y-%m-%d").or_else(|_| NaiveDate::parse_from_str(text, "%d/%m/%Y")).ok()
}

fn signed(row: &Row) -> Option<NaiveDate> {
    row.data.get("signed").and_then(Value::as_str).and_then(day).or_else(|| row.started_at.as_deref().and_then(day))
}

fn is_direct(modality: Option<&str>) -> bool {
    modality.is_some_and(|m| {
        let m = crate::collect::fold(m);
        m.contains("dispensa") || m.contains("inexigibilidade")
    })
}

fn signal(code: &'static str, value: f64, threshold: f64, subject: String, rows: &[&Row]) -> Signal {
    Signal {
        code,
        value: (value * 100.0).round() / 100.0,
        threshold,
        subject,
        spending_ids: rows.iter().map(|r| r.id.clone()).collect(),
        date: rows.iter().filter_map(|r| r.published_at.clone()).max(),
    }
}

/// One record's own signals: its value and term against what was planned, its supplier's age and
/// sanctions at signing.
fn record_signals(row: &Row) -> Vec<Signal> {
    let mut found = Vec::new();
    let subject = || row.label.chars().take(120).collect::<String>();
    match row.kind.as_str() {
        "purchase" => {
            if let (Some(planned), Some(actual)) = (row.planned.filter(|p| *p > 0.0), row.actual.filter(|a| *a > 0.0)) {
                let discount = 1.0 - actual / planned;
                if actual > planned * 1.005 {
                    found.push(signal("over_estimate", (actual / planned - 1.0) * 100.0, 0.0, subject(), &[row]));
                } else if (0.0..=LOW_DISCOUNT).contains(&discount) && !is_direct(row.modality.as_deref()) {
                    found.push(signal("low_discount", discount * 100.0, LOW_DISCOUNT * 100.0, subject(), &[row]));
                }
            }
        }
        "contract" => {
            if let (Some(planned), Some(actual)) = (row.planned.filter(|p| *p > 0.0), row.actual) {
                let increase = actual / planned - 1.0;
                if increase > VALUE_INCREASE {
                    found.push(signal("value_increase", increase * 100.0, VALUE_INCREASE * 100.0, subject(), &[row]));
                }
            }
            let dates = (row.started_at.as_deref().and_then(day), row.due_at.as_deref().and_then(day), row.ends_at.as_deref().and_then(day));
            if let (Some(start), Some(due), Some(ends)) = dates {
                let original = (due - start).num_days();
                let extra = (ends - due).num_days();
                if original > 0 && extra as f64 > original as f64 * TERM_EXTENDED {
                    found.push(signal("term_extended", extra as f64, (original as f64 * TERM_EXTENDED).round(), subject(), &[row]));
                }
            }
            if let (Some(company), Some(signed)) = (&row.company, signed(row)) {
                let supplier = row.supplier.clone().unwrap_or_default();
                if let Some(opened) = company.get("abertura").and_then(Value::as_str).and_then(day) {
                    let age = (signed - opened).num_days();
                    if (0..YOUNG_COMPANY_DAYS).contains(&age) {
                        found.push(signal("young_company", age as f64, YOUNG_COMPANY_DAYS as f64, supplier.clone(), &[row]));
                    }
                }
                let in_force = company.get("sanctions").and_then(Value::as_array).into_iter().flatten().any(|s| {
                    let from = s.get("inicio").and_then(Value::as_str).and_then(day);
                    let to = s.get("fim").and_then(Value::as_str).and_then(day);
                    from.is_some_and(|f| f <= signed) && to.map_or(true, |t| signed <= t)
                });
                if in_force {
                    found.push(signal("sanctioned_at_signing", 0.0, 0.0, supplier, &[row]));
                }
            }
        }
        _ => {}
    }
    found
}

/// A body's year: one supplier with most of its contracts, or most of its tenders by direct contracting.
fn body_signals(rows: &[Row]) -> Vec<Signal> {
    let mut found = Vec::new();
    let mut years: HashMap<(String, i32, &str), Vec<&Row>> = HashMap::new();
    for row in rows.iter().filter(|r| r.body_cnpj.is_some()) {
        let year = match row.kind.as_str() {
            "contract" => signed(row),
            "purchase" => row.published_at.as_deref().and_then(day),
            _ => None,
        };
        if let Some(year) = year {
            years.entry((row.body_cnpj.clone().unwrap_or_default(), chrono::Datelike::year(&year), row.kind.as_str())).or_default().push(row);
        }
    }
    for ((_, year, kind), rows) in years {
        let value = |r: &&Row| r.actual.or(r.planned).unwrap_or(0.0);
        let total: f64 = rows.iter().map(value).sum();
        if total < BODY_MIN_TOTAL || rows.len() < BODY_MIN_RECORDS {
            continue;
        }
        let body = rows[0].body.clone().unwrap_or_default();
        if kind == "contract" {
            let mut by_supplier: HashMap<&str, Vec<&Row>> = HashMap::new();
            for row in rows.iter().filter(|r| r.supplier_cnpj.is_some()) {
                by_supplier.entry(row.supplier_cnpj.as_deref().unwrap_or_default()).or_default().push(row);
            }
            if let Some((_, top)) = by_supplier.into_iter().max_by(|a, b| a.1.iter().map(value).sum::<f64>().total_cmp(&b.1.iter().map(value).sum::<f64>())) {
                let share = top.iter().map(value).sum::<f64>() / total;
                if share > TOP_SUPPLIER_SHARE {
                    let subject = format!("{} · {body} · {year}", top[0].supplier.clone().unwrap_or_default());
                    found.push(signal("top_supplier", share * 100.0, TOP_SUPPLIER_SHARE * 100.0, subject, &top));
                }
            }
        } else {
            let direct: Vec<&Row> = rows.iter().copied().filter(|r| is_direct(r.modality.as_deref())).collect();
            let share = direct.iter().map(value).sum::<f64>() / total;
            if share > DIRECT_SHARE {
                found.push(signal("direct_share", share * 100.0, DIRECT_SHARE * 100.0, format!("{body} · {year}"), &direct));
            }
        }
    }
    found
}

/// The newest year of the budget: funções spending well behind the year's pace, or whose dotação
/// moved far from the initial budget.
fn budget_signals(rows: &[Row]) -> Vec<Signal> {
    let Some(year) = rows.iter().filter(|r| r.kind == "budget").filter_map(|r| r.data.get("year").and_then(Value::as_i64)).max() else { return Vec::new() };
    let lines: Vec<&Row> = rows.iter().filter(|r| r.kind == "budget" && r.data.get("year").and_then(Value::as_i64) == Some(year)).collect();
    let total: f64 = lines.iter().filter_map(|r| r.planned).sum();
    let mut found = Vec::new();
    for line in lines {
        let (Some(planned), Some(settled)) = (line.planned, line.actual) else { continue };
        if total <= 0.0 || planned < total * BUDGET_MIN_SHARE {
            continue;
        }
        let subject = format!("{} · {year}", line.label);
        let period = line.data.get("period").and_then(Value::as_f64).unwrap_or(0.0);
        let pace = period / 6.0;
        // Early in the year everything is behind: from the 3rd bimester on
        if period >= 3.0 && settled / planned < pace * BUDGET_BEHIND {
            found.push(signal("budget_behind", settled / planned * 100.0, (pace * BUDGET_BEHIND * 100.0).round(), subject.clone(), &[line]));
        }
        let initial = line.data.get("initial").and_then(Value::as_f64).unwrap_or(0.0);
        if initial > 0.0 && (planned / initial - 1.0).abs() > BUDGET_RESHUFFLED {
            found.push(signal("budget_reshuffled", (planned / initial - 1.0) * 100.0, BUDGET_RESHUFFLED * 100.0, subject, &[line]));
        }
    }
    found
}

/// Suppliers of the same body with a partner in common (the Receita's partners, enrich.rs).
async fn shared_partners(pool: &SqlitePool, investigation_id: &str, rows: &[Row]) -> Result<Vec<Signal>> {
    let pairs: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT DISTINCT substr(a.key, 6), substr(b.key, 6), p.label FROM relations r1
         JOIN relations r2 ON r2.from_id = r1.from_id AND r2.to_id > r1.to_id AND r2.label = 'PARTNER_OF'
         JOIN entities a ON a.id = r1.to_id AND a.key LIKE 'cnpj:%'
         JOIN entities b ON b.id = r2.to_id AND b.key LIKE 'cnpj:%'
         JOIN entities p ON p.id = r1.from_id
         WHERE r1.label = 'PARTNER_OF' AND r1.investigation_id = ?",
    )
    .bind(investigation_id)
    .fetch_all(pool)
    .await?;
    let mut found = Vec::new();
    for (a, b, partner) in pairs {
        let of = |cnpj: &str| rows.iter().filter(|r| r.kind == "contract" && r.supplier_cnpj.as_deref() == Some(cnpj)).collect::<Vec<_>>();
        let (with_a, with_b) = (of(&a), of(&b));
        let same_body = with_a.iter().find(|ra| with_b.iter().any(|rb| rb.body_cnpj == ra.body_cnpj));
        if let Some(first) = same_body {
            let names = format!("{} · {} · {partner}", with_a[0].supplier.clone().unwrap_or_default(), with_b[0].supplier.clone().unwrap_or_default());
            let body = first.body_cnpj.clone();
            let rows: Vec<&Row> = with_a.into_iter().chain(with_b).filter(|r| r.body_cnpj == body).collect();
            found.push(signal("shared_partner", 0.0, 0.0, names, &rows));
        }
    }
    Ok(found)
}

async fn rows(pool: &SqlitePool, investigation_id: &str) -> Result<Vec<Row>> {
    Ok(sqlx::query_as(
        "SELECT s.id, s.kind, s.body_cnpj, s.body, s.supplier_cnpj, s.supplier, s.label, s.modality, s.planned, s.actual, s.published_at,
                s.started_at, s.due_at, s.ends_at, s.data,
                (SELECT e.attrs FROM entities e WHERE e.investigation_id = s.investigation_id AND e.key = 'cnpj:' || s.supplier_cnpj) AS company
         FROM spending s WHERE s.investigation_id = ?",
    )
    .bind(investigation_id)
    .fetch_all(pool)
    .await?)
}

/// Every signal of an investigation's records, the most recent first.
pub async fn signals(pool: &SqlitePool, investigation_id: &str) -> Result<Vec<Signal>> {
    let rows = rows(pool, investigation_id).await?;
    let mut found: Vec<Signal> = rows.iter().flat_map(record_signals).collect();
    found.extend(body_signals(&rows));
    found.extend(budget_signals(&rows));
    found.extend(shared_partners(pool, investigation_id, &rows).await?);
    found.sort_by(|a, b| b.date.cmp(&a.date).then(a.code.cmp(b.code)));
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn row(kind: &str, planned: f64, actual: Option<f64>) -> Row {
        Row {
            id: "r".into(),
            kind: kind.into(),
            body_cnpj: Some("1".into()),
            body: Some("Prefeitura".into()),
            supplier_cnpj: Some("11222333000181".into()),
            supplier: Some("Construtora".into()),
            label: "Obra".into(),
            modality: Some("Concorrência".into()),
            planned: Some(planned),
            actual,
            published_at: Some("2026-03-01".into()),
            started_at: Some("2026-03-01".into()),
            due_at: Some("2026-12-31".into()),
            ends_at: Some("2026-12-31".into()),
            data: Json(json!({"signed": "2026-02-20"})),
            company: None,
        }
    }

    fn codes(signals: &[Signal]) -> Vec<&str> {
        signals.iter().map(|s| s.code).collect()
    }

    #[test]
    fn tenders_awarded_at_their_estimate_or_above_it() {
        assert_eq!(codes(&record_signals(&row("purchase", 1000.0, Some(995.0)))), ["low_discount"]);
        assert!(record_signals(&row("purchase", 1000.0, Some(980.0))).is_empty());
        assert_eq!(codes(&record_signals(&row("purchase", 1000.0, Some(1100.0)))), ["over_estimate"]);
        // A dispensa is priced at the estimate by design
        let direct = Row { modality: Some("Dispensa".into()), ..row("purchase", 1000.0, Some(1000.0)) };
        assert!(record_signals(&direct).is_empty());
        // Not awarded yet
        assert!(record_signals(&row("purchase", 1000.0, None)).is_empty());
    }

    #[test]
    fn contracts_that_grew_past_the_law_or_their_term() {
        // 25% is the limit, not a signal
        assert!(record_signals(&row("contract", 1000.0, Some(1250.0))).is_empty());
        let grown = record_signals(&row("contract", 1000.0, Some(1300.0)));
        assert_eq!((grown[0].code, grown[0].value), ("value_increase", 30.0));
        // 305 days signed; 182 days more is past half of it
        let late = Row { ends_at: Some("2027-07-01".into()), ..row("contract", 1000.0, Some(1000.0)) };
        assert_eq!(codes(&record_signals(&late)), ["term_extended"]);
        let on_time = Row { ends_at: Some("2027-02-01".into()), ..row("contract", 1000.0, Some(1000.0)) };
        assert!(record_signals(&on_time).is_empty());
    }

    #[test]
    fn the_supplier_at_signing_young_or_sanctioned() {
        let company = |abertura: &str, sanctions: Value| Row { company: Some(Json(json!({"abertura": abertura, "sanctions": sanctions}))), ..row("contract", 1000.0, Some(1000.0)) };
        assert_eq!(codes(&record_signals(&company("2025-12-01", json!([])))), ["young_company"]);
        assert!(record_signals(&company("2020-01-01", json!([]))).is_empty());
        // CEIS dates are dd/mm/yyyy; an open end is still in force
        let sanction = json!([{"cadastro": "CEIS", "inicio": "01/01/2026", "fim": ""}]);
        assert_eq!(codes(&record_signals(&company("2020-01-01", sanction))), ["sanctioned_at_signing"]);
        let over = json!([{"cadastro": "CEIS", "inicio": "01/01/2024", "fim": "31/12/2025"}]);
        assert!(record_signals(&company("2020-01-01", over)).is_empty());
    }

    #[test]
    fn a_body_whose_year_went_mostly_to_one_supplier_or_without_competition() {
        let contract = |id: &str, cnpj: &str, value: f64| Row { id: id.into(), supplier_cnpj: Some(cnpj.into()), ..row("contract", value, Some(value)) };
        let mut rows: Vec<Row> = (0..4).map(|i| contract(&format!("small{i}"), &format!("{i}"), 50_000.0)).collect();
        rows.push(contract("big", "9", 600_000.0));
        let found = body_signals(&rows);
        assert_eq!(codes(&found), ["top_supplier"]);
        assert_eq!(found[0].spending_ids, ["big"]);

        let purchase = |id: &str, modality: &str| Row { id: id.into(), modality: Some(modality.into()), ..row("purchase", 200_000.0, None) };
        let tenders = vec![purchase("a", "Dispensa"), purchase("b", "Inexigibilidade"), purchase("c", "Pregão - Eletrônico"), purchase("d", "Pregão - Eletrônico"), purchase("e", "Pregão - Eletrônico")];
        let found = body_signals(&tenders);
        assert_eq!((codes(&found), found[0].value), (vec!["direct_share"], 40.0));
    }

    #[test]
    fn funcoes_behind_the_years_pace_or_moved_from_the_initial_budget() {
        let line = |label: &str, period: i64, initial: f64, planned: f64, settled: f64| Row {
            label: label.into(),
            data: Json(json!({"year": 2026, "period": period, "initial": initial})),
            ..row("budget", planned, Some(settled))
        };
        // 4th bimester: 2/3 of the year gone, 20% spent
        let found = budget_signals(&[line("Urbanismo", 4, 100.0, 100.0, 20.0), line("Saúde", 4, 1000.0, 1000.0, 600.0)]);
        assert_eq!(codes(&found), ["budget_behind"]);
        assert_eq!(budget_signals(&[line("Saneamento", 4, 100.0, 160.0, 100.0), line("Saúde", 4, 1000.0, 1000.0, 600.0)])[0].code, "budget_reshuffled");
        // The 1st bimester is behind by nature
        assert!(budget_signals(&[line("Urbanismo", 1, 100.0, 100.0, 1.0)]).is_empty());
    }
}
