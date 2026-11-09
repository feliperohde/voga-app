//! A city's budget by função, from the Tesouro's SICONFI (open API, no key): annex 2 of the RREO,
//! which every city hall reports each two months, with the dotação initial and updated (what the
//! budget planned) and the despesas empenhadas and liquidadas so far (what was spent). One record
//! per função and year (spending.rs), overwritten by each newer bimester (the values add up from
//! January), and one document per year and bimester for search and Ask. The source's id is the
//! city's IBGE code.

use anyhow::Result;
use chrono::{Datelike, Duration, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::json;

use super::{brl, Ctx, Doc};
use crate::collect::{fetch, fold};
use crate::spending::{self, Record};

pub const KIND: &str = "siconfi_rreo";
const API: &str = "https://apidatalake.tesouro.gov.br/ords/siconfi/tt/rreo";
const SITE: &str = "SICONFI (Tesouro Nacional)";

/// The 28 funções of public spending (Portaria MOG 42/1999). The annex also lists their
/// subfunções and the Reserva de Contingência (money set aside, not spent by design): left out.
const FUNCTIONS: [&str; 28] = [
    "Legislativa",
    "Judiciária",
    "Essencial à Justiça",
    "Administração",
    "Defesa Nacional",
    "Segurança Pública",
    "Relações Exteriores",
    "Assistência Social",
    "Previdência Social",
    "Saúde",
    "Trabalho",
    "Educação",
    "Cultura",
    "Direitos da Cidadania",
    "Urbanismo",
    "Habitação",
    "Saneamento",
    "Gestão Ambiental",
    "Ciência e Tecnologia",
    "Agricultura",
    "Organização Agrária",
    "Indústria",
    "Comércio e Serviços",
    "Comunicações",
    "Energia",
    "Transporte",
    "Desporto e Lazer",
    "Encargos Especiais",
];

#[derive(Debug, Deserialize)]
struct Page {
    items: Vec<Item>,
}

#[derive(Debug, Deserialize)]
struct Item {
    rotulo: String,
    conta: String,
    coluna: String,
    valor: Option<f64>,
}

#[derive(Debug, Default, PartialEq)]
struct Line {
    function: &'static str,
    initial: f64,
    updated: f64,
    committed: f64,
    settled: f64,
}

/// The funções of a report (one row per função and column), in the Portaria's order.
fn lines(items: &[Item]) -> Vec<Line> {
    let mut found: Vec<Line> = Vec::new();
    for item in items.iter().filter(|i| fold(&i.rotulo).starts_with("total das despesas exceto intra")) {
        let conta = fold(item.conta.trim());
        let Some(function) = FUNCTIONS.iter().find(|f| fold(f) == conta) else { continue };
        let index = match found.iter().position(|l| l.function == *function) {
            Some(index) => index,
            None => {
                found.push(Line { function, ..Default::default() });
                found.len() - 1
            }
        };
        let line = &mut found[index];
        let value = item.valor.unwrap_or(0.0);
        let column = fold(&item.coluna);
        if column.starts_with("dotacao inicial") {
            line.initial = value;
        } else if column.starts_with("dotacao atualizada") {
            line.updated = value;
        } else if column.starts_with("despesas empenhadas ate o bimestre") {
            line.committed = value;
        } else if column.starts_with("despesas liquidadas ate o bimestre") {
            line.settled = value;
        }
    }
    found.sort_by_key(|l| FUNCTIONS.iter().position(|f| f == &l.function));
    found
}

/// The last day of a bimester.
fn period_end(year: i32, period: u32) -> String {
    let next = if period >= 6 { NaiveDate::from_ymd_opt(year + 1, 1, 1) } else { NaiveDate::from_ymd_opt(year, period * 2 + 1, 1) };
    next.map(|d| (d - Duration::days(1)).format("%Y-%m-%d").to_string()).unwrap_or_else(|| format!("{year}-12-31"))
}

fn percent(part: f64, whole: f64) -> String {
    if whole > 0.0 {
        format!("{:.0}%", part / whole * 100.0)
    } else {
        "–".into()
    }
}

/// Last year (until its 6th bimester is in) and this year: the newest bimester reported.
pub async fn run(ctx: &mut Ctx<'_>) -> Result<()> {
    let ibge = ctx.source.url.clone();
    let this_year = Utc::now().year();
    for year in [this_year - 1, this_year] {
        let done: u32 = ctx.cursor(&year.to_string()).await?.and_then(|p| p.parse().ok()).unwrap_or(0);
        for period in ((done + 1)..=6).rev() {
            let url = format!("{API}?an_exercicio={year}&nr_periodo={period}&co_tipo_demonstrativo=RREO&no_anexo=RREO-Anexo%2002&id_ente={ibge}");
            let page: Page = fetch::get_json(&url).await?;
            let found = lines(&page.items);
            if found.is_empty() {
                continue;
            }
            save(ctx, &ibge, year, period, &url, &found).await?;
            ctx.set_cursor(&year.to_string(), &period.to_string()).await?;
            break;
        }
    }
    Ok(())
}

async fn save(ctx: &mut Ctx<'_>, ibge: &str, year: i32, period: u32, url: &str, found: &[Line]) -> Result<()> {
    let (investigation, source) = (ctx.investigation().to_string(), ctx.source.id.clone());
    let reported = period_end(year, period);
    for line in found {
        let record = Record {
            kind: "budget",
            reference: format!("{ibge}/{year}/{}", line.function),
            label: line.function.to_string(),
            status: Some(format!("{period}º bimestre")),
            planned: Some(line.updated),
            actual: Some(line.settled),
            published_at: Some(reported.clone()),
            started_at: Some(format!("{year}-01-01")),
            due_at: Some(format!("{year}-12-31")),
            url: url.to_string(),
            data: json!({"year": year, "period": period, "initial": line.initial, "updated": line.updated, "committed": line.committed, "settled": line.settled}),
            ..Default::default()
        };
        spending::upsert(ctx.pool, &investigation, Some(&source), &record).await?;
    }
    let (updated, settled): (f64, f64) = found.iter().fold((0.0, 0.0), |(u, s), l| (u + l.updated, s + l.settled));
    let title = format!("Orçamento de {} em {year} até o {period}º bimestre: {} liquidados de {} previstos", ctx.name, brl(settled), brl(updated));
    let text = format!(
        "{title} ({}).\n\nPor função: dotação inicial, dotação atualizada, empenhado e liquidado até o bimestre.\n\n{}",
        percent(settled, updated),
        found
            .iter()
            .map(|l| format!(
                "- {}: inicial {}; atualizada {}; empenhado {}; liquidado {} ({} do previsto)",
                l.function,
                brl(l.initial),
                brl(l.updated),
                brl(l.committed),
                brl(l.settled),
                percent(l.settled, l.updated)
            ))
            .collect::<Vec<_>>()
            .join("\n")
    );
    ctx.document(Doc { url, kind: "budget", title: &title, author: None, site: Some(SITE), published_at: Some(&reported), text: &text, note: None }).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(conta: &str, coluna: &str, valor: f64) -> Item {
        Item { rotulo: "Total das Despesas Exceto Intra-Orçamentárias".into(), conta: conta.into(), coluna: coluna.into(), valor: Some(valor) }
    }

    #[test]
    fn the_report_becomes_one_line_per_funcao() {
        let items = vec![
            item("Educação", "DOTAÇÃO INICIAL", 10.0),
            item("Saúde", "DOTAÇÃO INICIAL", 14782071.04),
            item("Saúde", "DOTAÇÃO ATUALIZADA (a)", 19994717.39),
            item("Saúde", "DESPESAS EMPENHADAS NO BIMESTRE", 4049591.1),
            item("Saúde", "DESPESAS EMPENHADAS ATÉ O BIMESTRE (b)", 18340629.3),
            item("Saúde", "DESPESAS LIQUIDADAS ATÉ O BIMESTRE (d)", 17471157.51),
            item("Saúde", "% (d/total d)", 32.28),
            // A subfunção, the reserve and the total are not funções
            item("Atenção Básica", "DOTAÇÃO INICIAL", 13688000.0),
            item("Reserva de Contingência", "DOTAÇÃO INICIAL", 500.0),
            item("DESPESAS (EXCETO INTRA-ORÇAMENTÁRIAS) (I)", "DOTAÇÃO INICIAL", 99.0),
            Item { rotulo: "Despesas Intra-Orçamentárias".into(), conta: "Saúde".into(), coluna: "DOTAÇÃO INICIAL".into(), valor: Some(1.0) },
        ];
        let found = lines(&items);
        assert_eq!(found.iter().map(|l| l.function).collect::<Vec<_>>(), ["Saúde", "Educação"]);
        assert_eq!(found[0], Line { function: "Saúde", initial: 14782071.04, updated: 19994717.39, committed: 18340629.3, settled: 17471157.51 });
    }

    #[test]
    fn bimesters_end_with_their_second_month() {
        assert_eq!(period_end(2025, 1), "2025-02-28");
        assert_eq!(period_end(2024, 1), "2024-02-29");
        assert_eq!(period_end(2025, 4), "2025-08-31");
        assert_eq!(period_end(2025, 6), "2025-12-31");
    }
}
