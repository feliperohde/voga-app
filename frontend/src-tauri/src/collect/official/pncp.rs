//! A city hall's purchases (licitações) and contracts from the PNCP (Portal Nacional de
//! Contratações Públicas, open API, no key), linked to the mayor: one document per day of
//! publication for each, from the start of the term, a month at a time. The source's id is the
//! city's IBGE code; the hall is spread over many CNPJs (secretariats, subprefeituras, funds…),
//! learned from the purchases published in the city by municipal executive bodies.
//!
//! Each purchase and contract is also a record (spending.rs): estimated vs awarded, value and
//! end as published vs after the aditivos (its termos, read when the contract is opened). Every
//! supplier with a CNPJ is a company of the graph; only the year's biggest and those already
//! followed are tied to the hall (spending::link_suppliers), and a contract that says which
//! followed amendment paid it ties the amendment to the supplier (FUNDS).

use anyhow::Result;
use chrono::{Datelike, Duration, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::SqlitePool;
use std::collections::{BTreeMap, BTreeSet};

use super::{brl, Ctx, Doc, OfficialMatch};
use crate::collect::{fetch, fold};
use crate::graph::{entity, relate};
use crate::spending::{self, Record};

pub const KIND: &str = "pncp_prefeitura";
const API: &str = "https://pncp.gov.br/api/consulta/v1";
const SITE: &str = "PNCP";
/// ponytail: the current mayoral term (2025–2028); take it from the candidacy when older terms matter.
const TERM_START: &str = "2025-01-01";
/// PNCP's modality codes (pregão, dispensa, concorrência…); the purchases search needs one per call.
const MODALITIES: std::ops::RangeInclusive<u8> = 1..=13;
/// Windows fetched per run (hourly): a term's backlog takes hours, without holding the worker.
const MONTHS_PER_RUN: usize = 2;
/// Time a run may take: a big city's month can take longer, so its window shrinks (and grows
/// back while it fits), and the other sources are not kept waiting.
const RUN_BUDGET_MS: i64 = 4 * 60_000;
/// The longest window, in days (it never crosses a month either).
const MAX_SPAN: i64 = 31;
const OUT_OF_TIME: &str = "PNCP: out of time";

/// When this run must stop (Unix ms).
static UNTIL: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

fn out_of_time() -> bool {
    crate::collect::scheduler::past_deadline() || Utc::now().timestamp_millis() >= UNTIL.load(std::sync::atomic::Ordering::Relaxed)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page<T> {
    data: Vec<T>,
    total_paginas: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Body {
    cnpj: String,
    razao_social: String,
    poder_id: Option<String>,
    esfera_id: Option<String>,
}

impl Body {
    /// The city's own executive (not the state's or the Union's bodies in town, nor the Câmara).
    /// Many city halls publish with poder "N" (not informed), so only the Legislative and the
    /// Judiciary are left out.
    fn municipal_executive(&self) -> bool {
        self.esfera_id.as_deref() == Some("M") && !matches!(self.poder_id.as_deref(), Some("L" | "J"))
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Unit {
    nome_unidade: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Purchase {
    orgao_entidade: Body,
    unidade_orgao: Option<Unit>,
    numero_controle_pncp: Option<String>,
    ano_compra: i64,
    sequencial_compra: i64,
    objeto_compra: Option<String>,
    valor_total_estimado: Option<f64>,
    valor_total_homologado: Option<f64>,
    modalidade_nome: Option<String>,
    situacao_compra_nome: Option<String>,
    data_publicacao_pncp: String,
    data_abertura_proposta: Option<String>,
    data_encerramento_proposta: Option<String>,
    processo: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Contract {
    orgao_entidade: Body,
    unidade_orgao: Option<Unit>,
    numero_controle_pncp: Option<String>,
    numero_controle_pncp_compra: Option<String>,
    ano_contrato: i64,
    sequencial_contrato: i64,
    tipo_pessoa: Option<String>,
    ni_fornecedor: Option<String>,
    nome_razao_social_fornecedor: Option<String>,
    objeto_contrato: Option<String>,
    valor_inicial: Option<f64>,
    valor_global: Option<f64>,
    data_assinatura: Option<String>,
    data_vigencia_inicio: Option<String>,
    data_vigencia_fim: Option<String>,
    data_publicacao_pncp: String,
    processo: Option<String>,
    emenda_parlamentar: Option<Value>,
}

impl Contract {
    /// The supplier's CNPJ; None for a person (whose CPF is never kept).
    fn cnpj(&self) -> Option<String> {
        let digits: String = self.ni_fornecedor.as_deref().unwrap_or("").chars().filter(char::is_ascii_digit).collect();
        (self.tipo_pessoa.as_deref() == Some("PJ") && digits.len() == 14).then_some(digits)
    }

    /// The Portal da Transparência code of the amendment that paid it, when the contract says.
    fn amendment(&self) -> Option<String> {
        let text = match self.emenda_parlamentar.as_ref()? {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            _ => return None,
        };
        let digits: String = text.chars().filter(char::is_ascii_digit).collect();
        (digits.len() == 12).then_some(digits)
    }

    /// As a record. The value planned is `valorGlobal` (the whole contract: some bodies put one
    /// installment in `valorInicial`); the aditivos add to it when read (spending::refresh_terms).
    fn record(&self) -> Record {
        let reference = self.numero_controle_pncp.clone().unwrap_or_else(|| format!("{}-2-{:06}/{}", self.orgao_entidade.cnpj, self.sequencial_contrato, self.ano_contrato));
        let end = self.data_vigencia_fim.clone().filter(|d| !d.is_empty());
        Record {
            kind: "contract",
            reference,
            parent: self.numero_controle_pncp_compra.clone(),
            body_cnpj: Some(self.orgao_entidade.cnpj.clone()),
            body: Some(body_name(&self.orgao_entidade, &self.unidade_orgao)),
            supplier_cnpj: self.cnpj(),
            supplier: self.nome_razao_social_fornecedor.clone(),
            label: opt(&self.objeto_contrato).to_string(),
            planned: self.valor_global,
            actual: self.valor_global,
            published_at: self.data_publicacao_pncp.get(..10).map(str::to_string),
            started_at: self.data_vigencia_inicio.clone(),
            due_at: end.clone(),
            ends_at: end,
            url: format!("https://pncp.gov.br/app/contratos/{}/{}/{}", self.orgao_entidade.cnpj, self.ano_contrato, self.sequencial_contrato),
            data: json!({"signed": self.data_assinatura, "initial": self.valor_inicial, "process": self.processo, "amendment": self.amendment()}),
            ..Default::default()
        }
    }
}

impl Purchase {
    /// As a record: estimated (planned) vs awarded (actual, once homologated), and the window for
    /// proposals.
    fn record(&self) -> Record {
        let reference = self.numero_controle_pncp.clone().unwrap_or_else(|| format!("{}-1-{:06}/{}", self.orgao_entidade.cnpj, self.sequencial_compra, self.ano_compra));
        Record {
            kind: "purchase",
            reference,
            body_cnpj: Some(self.orgao_entidade.cnpj.clone()),
            body: Some(body_name(&self.orgao_entidade, &self.unidade_orgao)),
            label: opt(&self.objeto_compra).to_string(),
            modality: self.modalidade_nome.clone(),
            status: self.situacao_compra_nome.clone(),
            planned: self.valor_total_estimado,
            actual: self.valor_total_homologado.filter(|v| *v > 0.0),
            published_at: self.data_publicacao_pncp.get(..10).map(str::to_string),
            started_at: self.data_abertura_proposta.clone(),
            due_at: self.data_encerramento_proposta.clone(),
            url: format!("https://pncp.gov.br/app/editais/{}/{}/{}", self.orgao_entidade.cnpj, self.ano_compra, self.sequencial_compra),
            data: json!({"process": self.processo}),
            ..Default::default()
        }
    }
}

fn opt(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or("").trim()
}

fn body_name(body: &Body, unit: &Option<Unit>) -> String {
    match unit.as_ref().and_then(|u| u.nome_unidade.as_deref()).filter(|u| !u.is_empty() && *u != body.razao_social) {
        Some(unit) => format!("{} / {unit}", body.razao_social),
        None => body.razao_social.clone(),
    }
}

/// The next days to collect: after the last one done, `span` days at most, never past the end of
/// its month nor today.
fn window(last_done: NaiveDate, today: NaiveDate, span: i64) -> Option<(NaiveDate, NaiveDate)> {
    let from = last_done + Duration::days(1);
    let yesterday = today - Duration::days(1);
    if from > yesterday {
        return None;
    }
    let next_month = if from.month() == 12 { NaiveDate::from_ymd_opt(from.year() + 1, 1, 1) } else { NaiveDate::from_ymd_opt(from.year(), from.month() + 1, 1) }?;
    Some((from, (next_month - Duration::days(1)).min(yesterday).min(from + Duration::days(span.max(1) - 1))))
}

/// One page of a PNCP search (204: nothing). The PNCP answers 429 when asked too often, even at
/// Voga's 2 s per host: then it waits, longer each time.
async fn page<T: serde::de::DeserializeOwned>(url: &str) -> Result<Page<T>> {
    let mut attempt = 0;
    let fetched = loop {
        match fetch::get_body(url).await {
            // It also drops the connection when asked too often
            Err(e) if attempt < 4 && (e.to_string().contains("HTTP 429") || e.to_string().contains("reset by peer")) => {
                attempt += 1;
                log::info!("PNCP: too many requests, waiting {}s", 30 * attempt);
                tokio::time::sleep(std::time::Duration::from_secs(30 * attempt)).await;
            }
            result => break result?,
        }
    };
    if fetched.body.iter().all(u8::is_ascii_whitespace) {
        return Ok(Page { data: Vec::new(), total_paginas: 0 });
    }
    Ok(serde_json::from_slice(&fetched.body)?)
}

async fn all<T: serde::de::DeserializeOwned>(url: &str, size: u32) -> Result<Vec<T>> {
    let mut items = Vec::new();
    let mut number = 1;
    loop {
        if out_of_time() {
            anyhow::bail!(OUT_OF_TIME);
        }
        let found: Page<T> = page(&format!("{url}&pagina={number}&tamanhoPagina={size}")).await?;
        items.extend(found.data);
        if number >= found.total_paginas {
            return Ok(items);
        }
        number += 1;
    }
}

fn purchase_line(p: &Purchase) -> String {
    let value = match p.valor_total_homologado {
        Some(v) if v > 0.0 => format!("homologado {}", brl(v)),
        _ => format!("estimado {}", brl(p.valor_total_estimado.unwrap_or(0.0))),
    };
    format!(
        "- {}: {} ({}; {}; {}; processo {}) https://pncp.gov.br/app/editais/{}/{}/{}",
        body_name(&p.orgao_entidade, &p.unidade_orgao),
        opt(&p.objeto_compra),
        opt(&p.modalidade_nome),
        value,
        opt(&p.situacao_compra_nome),
        opt(&p.processo),
        p.orgao_entidade.cnpj,
        p.ano_compra,
        p.sequencial_compra
    )
}

fn contract_line(c: &Contract) -> String {
    let supplier = match c.cnpj() {
        Some(cnpj) => format!("{} (CNPJ {cnpj})", opt(&c.nome_razao_social_fornecedor)),
        None => format!("{} (pessoa física)", opt(&c.nome_razao_social_fornecedor)),
    };
    let amendment = c.amendment().map(|a| format!("; emenda parlamentar {a}")).unwrap_or_default();
    format!(
        "- {}: {supplier} – {} – {}; assinado em {}, vigência de {} a {}; processo {}{amendment} https://pncp.gov.br/app/contratos/{}/{}/{}",
        body_name(&c.orgao_entidade, &c.unidade_orgao),
        opt(&c.objeto_contrato),
        brl(c.valor_global.unwrap_or(0.0)),
        opt(&c.data_assinatura),
        opt(&c.data_vigencia_inicio),
        opt(&c.data_vigencia_fim),
        opt(&c.processo),
        c.orgao_entidade.cnpj,
        c.ano_contrato,
        c.sequencial_contrato
    )
}

async fn find_entity(pool: &SqlitePool, investigation_id: &str, key: &str) -> Result<Option<String>> {
    Ok(sqlx::query_as::<_, (String,)>("SELECT id FROM entities WHERE investigation_id = ? AND key = ?").bind(investigation_id).bind(key).fetch_optional(pool).await?.map(|(id,)| id))
}

/// The supplier of a contract as a company of the graph (its sanctions are checked), and the
/// amendment that paid it, when the investigation follows that amendment (FUNDS). The hall's ties
/// are drawn per year (spending::link_suppliers).
async fn link_contract(pool: &SqlitePool, investigation_id: &str, c: &Contract, document_id: &str) -> Result<()> {
    let Some(cnpj) = c.cnpj() else { return Ok(()) };
    let supplier = entity(pool, investigation_id, "organization", &format!("cnpj:{cnpj}"), opt(&c.nome_razao_social_fornecedor), json!({"cnpj": cnpj}), None).await?;
    let Some(code) = c.amendment() else { return Ok(()) };
    let Some(amendment) = find_entity(pool, investigation_id, &format!("emenda:{code}")).await? else { return Ok(()) };
    let objeto: String = opt(&c.objeto_contrato).chars().take(200).collect();
    let props = json!({"valor": c.valor_global, "objeto": objeto, "orgao": c.orgao_entidade.razao_social, "pncp": format!("{}/{}/{}", c.orgao_entidade.cnpj, c.ano_contrato, c.sequencial_contrato)});
    relate(pool, investigation_id, &amendment, &supplier, "FUNDS", opt(&c.data_assinatura), props, Some(document_id)).await
}

fn by_day<T>(items: Vec<T>, day: impl Fn(&T) -> String) -> BTreeMap<String, Vec<T>> {
    let mut days: BTreeMap<String, Vec<T>> = BTreeMap::new();
    for item in items {
        days.entry(day(&item)).or_default().push(item);
    }
    days
}

fn br_date(iso: &str) -> String {
    match (iso.get(..4), iso.get(5..7), iso.get(8..10)) {
        (Some(y), Some(m), Some(d)) => format!("{d}/{m}/{y}"),
        _ => iso.to_string(),
    }
}

pub async fn run(ctx: &mut Ctx<'_>) -> Result<()> {
    let ibge = ctx.source.url.clone();
    let hall_name = ctx.source.title.as_deref().and_then(|t| t.split(" · ").next()).unwrap_or("Prefeitura").to_string();
    let hall = ctx.entity("organization", &format!("prefeitura:{ibge}"), &hall_name, json!({"ibge": ibge}), None).await?;
    // The mayor heads it; a city followed for its money is no one
    if ctx.target_kind == "person" {
        let person = ctx.person.clone();
        ctx.relate(&person, &hall, "HEADS", TERM_START, json!({}), None).await?;
    }
    let start = NaiveDate::parse_from_str(TERM_START, "%Y-%m-%d")?;
    UNTIL.store(Utc::now().timestamp_millis() + RUN_BUDGET_MS, std::sync::atomic::Ordering::Relaxed);
    for _ in 0..MONTHS_PER_RUN {
        let last_done = ctx.cursor("day").await?.and_then(|d| NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok()).unwrap_or(start - Duration::days(1));
        let span: i64 = ctx.cursor("span").await?.and_then(|s| s.parse().ok()).unwrap_or(MAX_SPAN);
        let Some((from, to)) = window(last_done, Utc::now().date_naive(), span) else { break };
        match collect_window(ctx, &ibge, &hall_name, &hall, from, to).await {
            Ok(()) => ctx.set_cursor("span", &(span * 2).min(MAX_SPAN).to_string()).await?,
            // Out of time: the records read so far are saved; the next run takes fewer days
            Err(e) if e.to_string() == OUT_OF_TIME => {
                log::info!("PNCP: {hall_name}: {} days did not fit in a run, next time {}", (to - from).num_days() + 1, (span / 2).max(1));
                ctx.set_cursor("span", &(span / 2).max(1).to_string()).await?;
                break;
            }
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

/// The purchases and contracts published from `from` to `to`; the cursor moves past them.
async fn collect_window(ctx: &mut Ctx<'_>, ibge: &str, hall_name: &str, hall: &str, from: NaiveDate, to: NaiveDate) -> Result<()> {
    let (a, b) = (from.format("%Y%m%d"), to.format("%Y%m%d"));

    let mut bodies: BTreeSet<String> = ctx.cursor("bodies").await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
    // The records are saved as they come (a big city's month takes a while); the day's documents
    // and the cursor at the end
    let (investigation, source) = (ctx.investigation().to_string(), ctx.source.id.clone());
    let mut purchases: Vec<Purchase> = Vec::new();
    for modality in MODALITIES {
        let url = format!("{API}/contratacoes/publicacao?dataInicial={a}&dataFinal={b}&codigoModalidadeContratacao={modality}&codigoMunicipioIbge={ibge}");
        for p in all::<Purchase>(&url, 50).await? {
            if p.orgao_entidade.municipal_executive() {
                bodies.insert(p.orgao_entidade.cnpj.clone());
                spending::upsert(ctx.pool, &investigation, Some(&source), &p.record()).await?;
                purchases.push(p);
            }
        }
    }
    // ponytail: a body that signs contracts without ever publishing a purchase here is missed until it does
    let mut contracts: Vec<Contract> = Vec::new();
    for cnpj in &bodies {
        let found = all::<Contract>(&format!("{API}/contratos?dataInicial={a}&dataFinal={b}&cnpjOrgao={cnpj}"), 500).await?;
        for c in &found {
            spending::upsert(ctx.pool, &investigation, Some(&source), &c.record()).await?;
        }
        contracts.extend(found);
    }

    let day = |iso: &String| iso.get(..10).unwrap_or("").to_string();
    for (day, list) in by_day(purchases, |p| day(&p.data_publicacao_pncp)) {
        let total: f64 = list.iter().map(|p| p.valor_total_estimado.unwrap_or(0.0)).sum();
        let title = format!("Licitações publicadas pela {hall_name} em {}: {} ({} estimados)", br_date(&day), list.len(), brl(total));
        let text = format!("{title}.\n\n{}", list.iter().map(purchase_line).collect::<Vec<_>>().join("\n"));
        let url = format!("https://pncp.gov.br/app/editais#prefeitura-{ibge}-{day}");
        ctx.document(Doc { url: &url, kind: "procurement", title: &title, author: None, site: Some(SITE), published_at: Some(&day), text: &text, note: None }).await?;
    }
    let mut last_doc = None;
    for (day, list) in by_day(contracts, |c| day(&c.data_publicacao_pncp)) {
        let total: f64 = list.iter().map(|c| c.valor_global.unwrap_or(0.0)).sum();
        let title = format!("Contratos publicados pela {hall_name} em {}: {} ({})", br_date(&day), list.len(), brl(total));
        let text = format!("{title}.\n\n{}", list.iter().map(contract_line).collect::<Vec<_>>().join("\n"));
        let url = format!("https://pncp.gov.br/app/contratos#prefeitura-{ibge}-{day}");
        let doc = ctx.document(Doc { url: &url, kind: "contract", title: &title, author: None, site: Some(SITE), published_at: Some(&day), text: &text, note: None }).await?;
        for c in &list {
            link_contract(ctx.pool, ctx.investigation(), c, &doc).await?;
        }
        last_doc = Some(doc);
    }
    if let Some(doc) = last_doc {
        spending::link_suppliers(ctx.pool, &investigation, &source, hall, &doc).await?;
    }

    ctx.set_cursor("bodies", &serde_json::to_string(&bodies)?).await?;
    ctx.set_cursor("day", &to.format("%Y-%m-%d").to_string()).await

}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Term {
    tipo_termo_contrato_nome: Option<String>,
    numero_termo_contrato: Option<String>,
    data_assinatura: Option<String>,
    valor_acrescido: Option<f64>,
    prazo_aditado_dias: Option<i64>,
    data_vigencia_fim: Option<String>,
    objeto_termo_contrato: Option<String>,
    qualificacao_acrescimo_supressao: Option<bool>,
    qualificacao_vigencia: Option<bool>,
    qualificacao_reajuste: Option<bool>,
}

/// The parts of a contract's PNCP number ("CNPJ-2-SEQUENCIAL/ANO"): the body, the year and the
/// sequence, as the integration API addresses it.
fn contract_path(reference: &str) -> Option<(String, String, u64)> {
    let (head, year) = reference.rsplit_once('/')?;
    let mut parts = head.split('-');
    let cnpj = parts.next()?.to_string();
    let sequence = parts.nth(1)?.parse().ok()?;
    Some((cnpj, year.to_string(), sequence))
}

/// A contract's termos (aditivos, apostilamentos…): what each added to the value, the days it
/// added and the new end.
pub async fn terms(reference: &str) -> Result<Vec<Value>> {
    let (cnpj, year, sequence) = contract_path(reference).ok_or_else(|| anyhow::anyhow!("Not a PNCP contract number: {reference}"))?;
    let fetched = fetch::get_body(&format!("https://pncp.gov.br/api/pncp/v1/orgaos/{cnpj}/contratos/{year}/{sequence}/termos")).await?;
    // 204: none
    if fetched.body.iter().all(u8::is_ascii_whitespace) {
        return Ok(Vec::new());
    }
    let found: Vec<Term> = serde_json::from_slice(&fetched.body)?;
    let mut terms: Vec<Value> = found
        .into_iter()
        .map(|t| {
            json!({
                "kind": t.tipo_termo_contrato_nome, "number": t.numero_termo_contrato, "signed": t.data_assinatura,
                "added": t.valor_acrescido.unwrap_or(0.0), "days": t.prazo_aditado_dias, "ends": t.data_vigencia_fim,
                "what": t.objeto_termo_contrato, "value": t.qualificacao_acrescimo_supressao, "term": t.qualificacao_vigencia,
                "adjustment": t.qualificacao_reajuste,
            })
        })
        .collect();
    terms.sort_by(|a, b| a["signed"].as_str().cmp(&b["signed"].as_str()));
    Ok(terms)
}

#[derive(Debug, Deserialize)]
struct City {
    id: i64,
    nome: String,
}

/// The city hall of a mayor's candidacy (the TSE gives only the city's name), to link.
pub async fn city_hall(uf: &str, city: &str) -> Result<Option<OfficialMatch>> {
    let cities: Vec<City> = fetch::get_json(&format!("https://servicodados.ibge.gov.br/api/v1/localidades/estados/{uf}/municipios")).await?;
    let wanted = fold(city);
    Ok(cities.into_iter().find(|c| fold(&c.nome) == wanted).map(|c| OfficialMatch {
        kind: KIND.into(),
        id: c.id.to_string(),
        label: format!("Prefeitura de {}", c.nome),
        detail: format!("PNCP · licitações e contratos da prefeitura ({uf}) desde {}", br_date(TERM_START)),
        similar: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contract(cnpj: &str, kind: &str, amendment: Value) -> Contract {
        serde_json::from_value(json!({
            "orgaoEntidade": {"cnpj": "13864377000130", "razaoSocial": "FUNDO MUNICIPAL DE SAUDE", "poderId": "E", "esferaId": "M"},
            "unidadeOrgao": {"nomeUnidade": "COORDENADORIA LESTE"},
            "anoContrato": 2026, "sequencialContrato": 9, "tipoPessoa": kind, "niFornecedor": cnpj,
            "nomeRazaoSocialFornecedor": "GRAFICA AURORA LTDA", "objetoContrato": "Impressão de cartilhas", "valorGlobal": 1000.5,
            "dataAssinatura": "2026-01-26", "dataVigenciaInicio": "2026-02-06", "dataVigenciaFim": "2026-12-31",
            "dataPublicacaoPncp": "2026-09-01T10:50:50", "processo": "6018.2026/1", "emendaParlamentar": amendment
        }))
        .unwrap()
    }

    #[test]
    fn windows_stay_in_a_month_and_never_reach_today() {
        let d = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        assert_eq!(window(d("2024-12-31"), d("2026-10-15"), 31), Some((d("2025-01-01"), d("2025-01-31"))));
        assert_eq!(window(d("2025-12-31"), d("2026-10-15"), 31), Some((d("2026-01-01"), d("2026-01-31"))));
        assert_eq!(window(d("2026-09-30"), d("2026-10-15"), 31), Some((d("2026-10-01"), d("2026-10-14"))));
        assert_eq!(window(d("2026-10-14"), d("2026-10-15"), 31), None);
        // A big city's window, shrunk after a run that did not fit
        assert_eq!(window(d("2025-01-31"), d("2026-10-15"), 7), Some((d("2025-02-01"), d("2025-02-07"))));
        assert_eq!(window(d("2025-02-27"), d("2026-10-15"), 7), Some((d("2025-02-28"), d("2025-02-28"))));
        assert_eq!(window(d("2025-02-27"), d("2026-10-15"), 0), Some((d("2025-02-28"), d("2025-02-28"))));
    }

    #[tokio::test]
    async fn company_suppliers_join_the_graph_and_followed_amendments_fund_them() {
        let options = sqlx::sqlite::SqliteConnectOptions::new().in_memory(true).foreign_keys(true);
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect_with(options).await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        sqlx::query("INSERT INTO investigations (id, name, created_at) VALUES ('inv', 'T', '2026')").execute(&pool).await.unwrap();
        let amendment = entity(&pool, "inv", "amendment", "emenda:202641320008", "Emenda", json!({}), None).await.unwrap();
        let doc = crate::collect::save_document(
            &pool,
            crate::collect::NewDocument { investigation_id: "inv", source_id: None, url: "u", kind: "contract", title: "t", author: None, site: None, published_at: None, lang: None, text: "x", segments: None, note: None },
        )
        .await
        .unwrap()
        .unwrap();
        let count = |sql: &'static str| {
            let pool = pool.clone();
            async move { sqlx::query_as::<_, (i64,)>(sql).fetch_one(&pool).await.unwrap().0 }
        };

        // A company: in the graph (its sanctions are checked), tied to nothing yet
        link_contract(&pool, "inv", &contract("99888777000166", "PJ", Value::Null), &doc).await.unwrap();
        assert_eq!(count("SELECT COUNT(*) FROM entities WHERE key = 'cnpj:99888777000166'").await, 1);
        assert_eq!(count("SELECT COUNT(*) FROM relations").await, 0);
        // A person: never a node
        link_contract(&pool, "inv", &contract("12345678901", "PF", Value::Null), &doc).await.unwrap();
        assert_eq!(count("SELECT COUNT(*) FROM entities WHERE key LIKE '%12345678901%'").await, 0);
        // Paid by a followed amendment
        link_contract(&pool, "inv", &contract("55666777000188", "PJ", json!("2026.4132.0008")), &doc).await.unwrap();
        let (from,): (String,) = sqlx::query_as("SELECT from_id FROM relations WHERE label = 'FUNDS'").fetch_one(&pool).await.unwrap();
        assert_eq!(from, amendment);

        let line = contract_line(&contract("12345678901", "PF", Value::Null));
        assert!(line.contains("pessoa física") && !line.contains("12345678901"), "CPF must not be written");
        assert_eq!(contract("12345678901", "PF", Value::Null).record().supplier_cnpj, None, "CPF must not be kept");
    }

    #[test]
    fn a_city_hall_is_any_municipal_body_but_the_camara() {
        let body = |esfera: &str, poder: &str| Body { cnpj: "1".into(), razao_social: "X".into(), poder_id: Some(poder.into()), esfera_id: Some(esfera.into()) };
        assert!(body("M", "E").municipal_executive());
        // Jales, Paverama: "N"
        assert!(body("M", "N").municipal_executive());
        assert!(!body("M", "L").municipal_executive());
        assert!(!body("E", "E").municipal_executive());
    }

    #[test]
    fn a_contract_is_a_record_of_its_whole_value_and_end() {
        let record = contract("11222333000181", "PJ", json!("2026.4132.0008")).record();
        assert_eq!(record.reference, "13864377000130-2-000009/2026");
        assert_eq!((record.planned, record.due_at.as_deref()), (Some(1000.5), Some("2026-12-31")));
        assert_eq!(record.data["amendment"], "202641320008");
        assert_eq!(contract_path("00394502000144-2-000130/2025"), Some(("00394502000144".into(), "2025".into(), 130)));
        assert_eq!(contract_path("nada"), None);
    }
}
