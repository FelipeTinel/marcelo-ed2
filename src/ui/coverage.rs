use crate::models::country::{CountryRecord, ItineraryRecommendation};
use crate::models::hash_table::HashTableMetrics;
use crate::models::network_service::ItineraryLatencyView;
use crate::ui::{escape_html, format_latency};

#[allow(clippy::too_many_arguments)]
pub fn render_coverage(
    countries: &[CountryRecord],
    metrics: &HashTableMetrics<CountryRecord>,
    query_code: &str,
    search_performed: bool,
    coverage_result: Option<&CountryRecord>,
    search_comparisons: usize,
    itinerary_raw: &str,
    itinerary_result: Option<&ItineraryRecommendation>,
    itinerary_route: Option<&ItineraryLatencyView>,
) -> String {
    let clear_btn = if search_performed {
        r##"<a href="#/cobertura" class="btn btn-outline">Limpar</a>"##
    } else {
        ""
    };

    let coverage_box = if search_performed {
        if let Some(c) = coverage_result {
            format!(
                r##"<div class="result-box result-success">
                    <div class="result-header">
                        <span class="status-pill status-ok">COBERTURA DISPONÍVEL</span>
                        <span class="metric-tag">Comparações na Hash: {comps}</span>
                    </div>
                    <ul class="result-list">
                        <li><strong>Código:</strong> {code}</li>
                        <li><strong>País:</strong> {country}</li>
                        <li><strong>Região:</strong> {region}</li>
                        <li><strong>Operadora:</strong> {provider}</li>
                        <li><strong>Tecnologia:</strong> <span class="tech-badge">{tech}</span></li>
                    </ul>
                </div>"##,
                comps = search_comparisons,
                code = escape_html(&c.code),
                country = escape_html(&c.country),
                region = escape_html(&c.region),
                provider = escape_html(&c.provider),
                tech = escape_html(&c.tech),
            )
        } else {
            format!(
                r##"<div class="result-box result-error">
                    <div class="result-header">
                        <span class="status-pill status-fail">SEM COBERTURA</span>
                        <span class="metric-tag">Comparações na Hash: {comps}</span>
                    </div>
                    <p>O código <strong>"{code}"</strong> não foi encontrado na Tabela Hash da GlobalSIM.</p>
                </div>"##,
                comps = search_comparisons,
                code = escape_html(query_code),
            )
        }
    } else {
        String::new()
    };

    let itinerary_box = if let Some(rec) = itinerary_result {
        if !rec.valid {
            format!(
                r##"<div class="result-box result-error"><p>{}</p></div>"##,
                escape_html(rec.error.as_deref().unwrap_or("Roteiro inválido."))
            )
        } else {
            let covered_chips = if !rec.covered.is_empty() {
                let chips: Vec<String> = rec
                    .covered
                    .iter()
                    .map(|item| {
                        format!(
                            r##"<span class="country-chip">{} · {} ({})</span>"##,
                            escape_html(&item.code),
                            escape_html(&item.country),
                            escape_html(&item.region)
                        )
                    })
                    .collect();
                format!(
                    r##"<p><strong>Destinos cobertos ({}):</strong> {}</p>"##,
                    rec.covered.len(),
                    chips.join(" ")
                )
            } else {
                String::new()
            };

            let uncovered_html = if !rec.uncovered.is_empty() {
                format!(
                    r##"<p class="text-danger"><strong>Sem cobertura:</strong> {}</p>"##,
                    escape_html(&rec.uncovered.join(", "))
                )
            } else {
                String::new()
            };

            let pkg_html = if let Some(pkg) = &rec.recommended_package {
                format!(
                    r##"<div class="package-recommendation">
                        <span class="pkg-label">Pacote Recomendado:</span>
                        <p><a class="link-action" href="#/clientes?roteiro={itinerary}">Associar recomendação a um cliente</a></p>
                        <h4>#{code} — {name}</h4>
                        <p>Franquia: <strong>{data}</strong> · Validade: <strong>{validity}</strong></p>
                    </div>"##,
                    itinerary = escape_html(itinerary_raw),
                    code = pkg.code,
                    name = escape_html(&pkg.name),
                    data = escape_html(&pkg.data),
                    validity = escape_html(&pkg.validity),
                )
            } else {
                r##"<p class="text-danger">Nenhum país do roteiro possui cobertura ativa para recomendar pacote.</p>"##.to_string()
            };

            let route_html = if let Some(r) = itinerary_route {
                if r.itinerary.valid {
                    let details = if r.itinerary.complete {
                        format!(
                            r##"<p><strong>Rota no Grafo (Dijkstra):</strong> {label}</p>
                            <p><strong>Latência acumulada da viagem:</strong> <span class="metric-tag">{lat} ms</span> · <strong>Saltos:</strong> {hops} · <strong>Comparações:</strong> {comps}</p>"##,
                            label = escape_html(&r.route_label),
                            lat = format_latency(r.itinerary.total_latency.unwrap_or(0.0)),
                            hops = r.itinerary.total_hops,
                            comps = r.itinerary.total_comparisons,
                        )
                    } else {
                        r##"<p class="text-danger">Alguns trechos do roteiro ainda não possuem conexão direta no Grafo.</p>"##.to_string()
                    };
                    format!(
                        r##"<div class="route-summary">{details}<p style="margin-bottom:0;"><a class="link-action" href="#/rede">Explorar rota detalhada no Grafo</a></p></div>"##,
                        details = details
                    )
                } else {
                    String::new()
                }
            } else {
                String::new()
            };

            format!(
                r##"<div class="result-box result-info">
                    <div class="result-header">
                        <strong>Análise do Roteiro</strong>
                        <span class="metric-tag">Total de comparações na Hash: {comps}</span>
                    </div>
                    {covered_chips}
                    {uncovered_html}
                    {pkg_html}
                    {route_html}
                </div>"##,
                comps = rec.total_hash_comparisons,
            )
        }
    } else {
        String::new()
    };

    let countries_table = if countries.is_empty() {
        r##"<p class="text-muted">Nenhum país cadastrado no momento.</p>"##.to_string()
    } else {
        let mut rows = String::new();
        for c in countries {
            rows.push_str(&format!(
                r##"<tr>
                    <td><span class="code-pill">{code}</span></td>
                    <td><strong>{country}</strong></td>
                    <td>{region}</td>
                    <td>{provider}</td>
                    <td><span class="tech-badge">{tech}</span></td>
                    <td><a href="#/cobertura?codigo={code}" class="link-action">Consultar Hash</a></td>
                </tr>"##,
                code = escape_html(&c.code),
                country = escape_html(&c.country),
                region = escape_html(&c.region),
                provider = escape_html(&c.provider),
                tech = escape_html(&c.tech),
            ));
        }
        format!(
            r##"<div class="table-responsive">
                <table class="data-table">
                    <thead>
                        <tr>
                            <th>Código</th>
                            <th>País</th>
                            <th>Região</th>
                            <th>Operadora Parceira</th>
                            <th>Tecnologia</th>
                            <th>Ação</th>
                        </tr>
                    </thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>"##
        )
    };

    format!(
        r##"<section class="hero-banner">
    <div>
        <h1>Conectividade Internacional por eSIM</h1>
        <p>Consulte em tempo real os países atendidos pela GlobalSIM utilizando busca direta em <strong>Tabela Hash</strong>.</p>
    </div>
    <div class="hero-stats">
        <div class="stat-box">
            <span class="stat-value">{size}</span>
            <span class="stat-label">Países Ativos</span>
        </div>
        <div class="stat-box">
            <span class="stat-value">{load_factor:.2}</span>
            <span class="stat-label">Fator de Carga (α)</span>
        </div>
    </div>
</section>

<div class="grid-2col">
    <section class="card">
        <h2>Verificar Cobertura por País</h2>
        <p class="text-muted">Informe o código ISO de 2 letras (ex: BR, IT, PT, US, JP) para buscar na Tabela Hash.</p>
        <form data-form="coverage-search" class="inline-form">
            <input type="text" name="codigo" value="{query_code}" placeholder="Ex: IT" maxlength="3" class="input-field input-code" required>
            <button type="submit" class="btn btn-primary">Verificar cobertura</button>
            {clear_btn}
        </form>
        {coverage_box}
    </section>

    <section class="card">
        <div class="card-title-row">
            <h2>Planejador de Roteiro &amp; Pacote</h2>
            <span class="badge-diff">Diferencial</span>
        </div>
        <p class="text-muted">Digite os códigos dos países da sua viagem separados por vírgula para verificar cobertura múltipla e o pacote ideal.</p>
        <form data-form="itinerary-search" class="inline-form">
            <input type="text" name="roteiro" value="{itinerary_raw}" placeholder="Ex: PT, ES, FR, IT" class="input-field" required>
            <button type="submit" class="btn btn-primary">Recomendar Pacote</button>
        </form>
        {itinerary_box}
    </section>
</div>

<section class="card">
    <div class="card-title-row">
        <h2>Preview do Mapa-Múndi de Cobertura</h2>
        <span class="text-muted">Clique em um marcador para inspecionar o país</span>
    </div>
    <div id="map-preview" class="map-container"></div>
</section>

<section class="card">
    <div class="card-title-row">
        <h2>Países Atendidos ({count})</h2>
        <a href="#/admin" class="btn btn-outline">Gerenciar no Painel Admin</a>
    </div>
    {countries_table}
</section>"##,
        size = metrics.size,
        load_factor = metrics.load_factor,
        query_code = escape_html(query_code),
        clear_btn = clear_btn,
        coverage_box = coverage_box,
        itinerary_raw = escape_html(itinerary_raw),
        itinerary_box = itinerary_box,
        count = countries.len(),
        countries_table = countries_table,
    )
}
