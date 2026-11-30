use crate::models::b_tree::BTreeMetrics;
use crate::models::client::Client;
use crate::models::client_service::DestinationConsultResult;
use crate::models::country::ItineraryRecommendation;
use crate::models::network_service::{ItineraryLatencyView, RouteView};
use crate::models::packages::Package;
use crate::ui::{escape_html, format_latency};

#[allow(clippy::too_many_arguments)]
pub fn render_clients(
    clients_page: &[Client],
    page: usize,
    pages: usize,
    editing: Option<&Client>,
    found: Option<&Client>,
    integrated: Option<&DestinationConsultResult>,
    integrated_route: Option<(&str, &RouteView)>,
    query: &str,
    origin_code: &str,
    destination: &str,
    itinerary: &str,
    recommendation: Option<&ItineraryRecommendation>,
    itinerary_route: Option<&ItineraryLatencyView>,
    error: Option<&str>,
    comparisons: usize,
    metrics: &BTreeMetrics<u64>,
    packages: &[Package],
) -> String {
    let error_html = if let Some(err) = error {
        format!(
            r##"<div class="alert alert-error" role="alert">{}</div>"##,
            escape_html(err)
        )
    } else {
        String::new()
    };

    let is_editing = editing.is_some();
    let form_title = if is_editing {
        "Alterar cliente"
    } else {
        "Cadastrar cliente"
    };
    let form_attr = if let Some(c) = editing {
        format!(r##"data-form="client-update" data-id="{}""##, c.id)
    } else {
        r##"data-form="client-create""##.to_string()
    };
    let id_val = editing.map(|c| c.id.to_string()).unwrap_or_default();
    let name_val = editing.map(|c| c.name.as_str()).unwrap_or("");
    let email_val = editing.map(|c| c.email.as_str()).unwrap_or("");
    let esim_val = editing.map(|c| c.esim.as_str()).unwrap_or("");
    let pkg_val = editing.map(|c| c.pacote).unwrap_or(101);
    let status_val = editing.map(|c| c.status.as_str()).unwrap_or("ativo");
    let readonly_attr = if is_editing { "readonly" } else { "" };

    let mut pkg_options = String::new();
    for p in packages {
        let sel = if p.code == pkg_val { " selected" } else { "" };
        pkg_options.push_str(&format!(
            r##"<option value="{code}"{sel}>{code} · {name} · {data} · {validity}</option>"##,
            code = p.code,
            sel = sel,
            name = escape_html(&p.name),
            data = escape_html(&p.data),
            validity = escape_html(&p.validity),
        ));
    }

    let mut status_options = String::new();
    for st in ["ativo", "inativo", "suspenso"] {
        let sel = if st == status_val { " selected" } else { "" };
        let label = match st {
            "ativo" => "Ativo",
            "inativo" => "Inativo",
            _ => "Suspenso",
        };
        status_options.push_str(&format!(r##"<option value="{st}"{sel}>{label}</option>"##));
    }

    let cancel_edit = if is_editing {
        r##"<a href="#/clientes" class="btn btn-outline">Cancelar edição</a>"##
    } else {
        ""
    };
    let submit_label = if is_editing {
        "Salvar alterações"
    } else {
        "Cadastrar"
    };

    let found_html = if let Some(f) = found {
        let box_cls = match f.status.as_str() {
            "ativo" => "result-success",
            "inativo" => "result-warning",
            _ => "result-error",
        };
        let pill_cls = match f.status.as_str() {
            "ativo" => "status-ok",
            "inativo" => "status-warning",
            _ => "status-fail",
        };
        let pkg_line = packages
            .iter()
            .find(|p| p.code == f.pacote)
            .map(|p| {
                format!(
                    "<p>Pacote: {} (#{}) · {} · {}</p>",
                    escape_html(&p.name),
                    p.code,
                    escape_html(&p.data),
                    escape_html(&p.validity)
                )
            })
            .unwrap_or_default();

        format!(
            r##"<div class="result-box {box_cls}">
                <div class="result-header">
                    <h3>{name} · #{id}</h3>
                    <span class="status-pill {pill_cls}">{status_upper}</span>
                </div>
                <p>{email}<br>eSIM: {esim}<br>Status: {status}</p>
                {pkg_line}
                <a href="#/clientes?editar={id}" class="btn btn-outline">Alterar cliente</a>
                <p class="text-muted">Comparações na Árvore B: {comparisons}</p>
            </div>"##,
            box_cls = box_cls,
            name = escape_html(&f.name),
            id = f.id,
            pill_cls = pill_cls,
            status_upper = escape_html(&f.status.to_uppercase()),
            email = escape_html(&f.email),
            esim = escape_html(&f.esim),
            status = escape_html(&f.status),
            pkg_line = pkg_line,
            comparisons = comparisons,
        )
    } else {
        String::new()
    };

    let integrated_html = if let Some(int) = integrated {
        let box_cls = match int.compatibility_status.as_str() {
            "ok" => "result-success",
            "warning" => "result-warning",
            _ => "result-error",
        };

        let country_block = if let Some(c) = &int.country {
            let pill_cls = if int.can_connect {
                "status-ok"
            } else if int.compatibility_status == "warning" {
                "status-warning"
            } else {
                "status-fail"
            };
            let pill_label = if int.can_connect {
                "USO LIBERADO"
            } else if int.compatibility_status == "warning" {
                "ATENÇÃO"
            } else {
                "INCOMPATÍVEL"
            };
            let msg_cls = if int.compatibility_status == "error" {
                "text-danger"
            } else {
                ""
            };
            let rec_btn = if !int.package_covers_destination.unwrap_or(false) {
                format!(
                    r##"<a href="#/clientes?id={}&roteiro={}" class="btn btn-outline">Recomendar pacote para {}</a>"##,
                    int.client.id,
                    escape_html(destination),
                    escape_html(destination),
                )
            } else {
                String::new()
            };

            format!(
                r##"<div class="result-header">
                    <h3>Cobertura disponível: {country}</h3>
                    <span class="status-pill {pill_cls}">{pill_label}</span>
                </div>
                <p>Região: {region}<br>Operadora: {provider}<br>Tecnologia: {tech}</p>
                <div class="compatibility-box">
                    <p class="{msg_cls}"><strong>Compatibilidade do cliente:</strong> {msg}</p>
                    {rec_btn}
                </div>"##,
                country = escape_html(&c.country),
                pill_cls = pill_cls,
                pill_label = pill_label,
                region = escape_html(&c.region),
                provider = escape_html(&c.provider),
                tech = escape_html(&c.tech),
                msg_cls = msg_cls,
                msg = escape_html(&int.compatibility_message),
                rec_btn = rec_btn,
            )
        } else {
            format!("<h3>Sem cobertura para {}</h3>", escape_html(destination))
        };

        let route_block = if let Some((orig, route)) = integrated_route {
            let route_inner = if route.found {
                format!(
                    r##"<div class="route-summary">
                        <p><strong>Melhor rota (Dijkstra):</strong> {label}</p>
                        <p><strong>Latência estimada:</strong> {lat} ms · <strong>Saltos:</strong> {hops}</p>
                    </div>"##,
                    label = escape_html(&route.route_label),
                    lat = format_latency(route.total_latency.unwrap_or(0.0)),
                    hops = route.hops.unwrap_or(0),
                )
            } else {
                format!(
                    r##"<p class="text-danger">Sem rota conectando {} até {} no Grafo.</p>"##,
                    escape_html(orig),
                    escape_html(&route.destination),
                )
            };
            format!(
                r##"{route_inner}<p class="text-muted">Comparações: Árvore B {tree_c} · Tabela Hash {hash_c} · Grafo {graph_c}</p>"##,
                route_inner = route_inner,
                tree_c = int.tree_comparisons,
                hash_c = int.hash_comparisons,
                graph_c = route.comparisons,
            )
        } else {
            format!(
                r##"<p class="text-muted">Comparações: Árvore B {} · Tabela Hash {}</p>"##,
                int.tree_comparisons, int.hash_comparisons
            )
        };

        format!(
            r##"<div class="result-box {box_cls}">{country_block}{route_block}</div>"##,
            box_cls = box_cls,
            country_block = country_block,
            route_block = route_block
        )
    } else {
        String::new()
    };

    let rec_html = if let Some(rec) = recommendation {
        if !rec.valid {
            format!(
                r##"<p class="text-danger">{}</p>"##,
                escape_html(rec.error.as_deref().unwrap_or("Roteiro inválido."))
            )
        } else {
            let covered_list = if rec.covered.is_empty() {
                "Nenhum".to_string()
            } else {
                rec.covered
                    .iter()
                    .map(|c| format!("{} ({})", escape_html(&c.country), escape_html(&c.code)))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let uncovered_html = if !rec.uncovered.is_empty() {
                format!(
                    r##"<p class="text-danger">Sem cobertura: {}. Corrija o roteiro antes de associar o pacote.</p>"##,
                    escape_html(&rec.uncovered.join(", "))
                )
            } else {
                String::new()
            };

            let pkg_block = if let Some(pkg) = &rec.recommended_package {
                let lat_line = if let Some(ir) = itinerary_route {
                    if ir.itinerary.valid && ir.itinerary.complete {
                        format!(
                            r##"<p><strong>Latência acumulada no Grafo (Dijkstra):</strong> {} ({} ms)</p>"##,
                            escape_html(&ir.route_label),
                            format_latency(ir.itinerary.total_latency.unwrap_or(0.0)),
                        )
                    } else {
                        String::new()
                    }
                } else {
                    String::new()
                };

                let assign_btn = if let Some(f) = found {
                    if rec.uncovered.is_empty() {
                        format!(
                            r##"<button type="button" class="btn btn-primary" data-action="assign-recommendation" data-id="{id}" data-roteiro="{itin}">Associar a {name} · {esim}</button>"##,
                            id = f.id,
                            itin = escape_html(itinerary),
                            name = escape_html(&f.name),
                            esim = escape_html(&f.esim),
                        )
                    } else {
                        String::new()
                    }
                } else {
                    String::new()
                };

                format!(
                    r##"<div class="package-recommendation"><h3>{}</h3><p>{} · {}</p></div>{}{}"##,
                    escape_html(&pkg.name),
                    escape_html(&pkg.data),
                    escape_html(&pkg.validity),
                    lat_line,
                    assign_btn,
                )
            } else {
                String::new()
            };

            format!(
                r##"<p>Destinos cobertos: {covered_list}</p>
                {uncovered_html}
                {pkg_block}
                <p class="text-muted">Comparações na Tabela Hash: {comps}</p>"##,
                covered_list = covered_list,
                uncovered_html = uncovered_html,
                pkg_block = pkg_block,
                comps = rec.total_hash_comparisons,
            )
        }
    } else {
        String::new()
    };

    let root_keys_str = metrics
        .root_keys
        .iter()
        .map(|k| k.to_string())
        .collect::<Vec<_>>()
        .join(", ");

    let mut table_rows = String::new();
    if clients_page.is_empty() {
        table_rows.push_str(r##"<tr><td colspan="7">Nenhum cliente cadastrado.</td></tr>"##);
    } else {
        for c in clients_page {
            table_rows.push_str(&format!(
                r##"<tr>
                    <td>{id}</td>
                    <td>{name}</td>
                    <td>{email}</td>
                    <td>{esim}</td>
                    <td>{pacote}</td>
                    <td>{status}</td>
                    <td><a href="#/clientes?id={id}">Consultar</a> · <a href="#/clientes?editar={id}">Alterar</a></td>
                </tr>"##,
                id = c.id,
                name = escape_html(&c.name),
                email = escape_html(&c.email),
                esim = escape_html(&c.esim),
                pacote = c.pacote,
                status = escape_html(&c.status),
            ));
        }
    }

    let prev_btn = if page > 1 {
        format!(
            r##"<a class="btn btn-outline" href="#/clientes?pagina={}">Anterior</a>"##,
            page - 1
        )
    } else {
        String::new()
    };
    let next_btn = if page < pages {
        format!(
            r##"<a class="btn btn-outline" href="#/clientes?pagina={}">Próxima</a>"##,
            page + 1
        )
    } else {
        String::new()
    };

    format!(
        r##"<div class="clients-page">
    <div class="page-header" style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:12px;">
        <div>
            <h1>Clientes e eSIMs</h1>
            <p class="text-muted">Gerencie seus clientes, pacotes e destinos de viagem na Árvore B.</p>
        </div>
        <button type="button" class="btn btn-outline" data-action="generate-clients">Gerar +100 Clientes Demo</button>
    </div>
    {error_html}
    <div class="grid-2col">
        <section class="card">
            <h2>{form_title}</h2>
            <form {form_attr} class="stack-form">
                <div class="form-group"><label for="client-id">ID único</label><input id="client-id" name="id" type="number" min="1" value="{id_val}" class="input-field" required {readonly_attr}></div>
                <div class="form-group"><label for="client-name">Nome</label><input id="client-name" name="name" value="{name_val}" class="input-field" required></div>
                <div class="form-group"><label for="client-email">E-mail</label><input id="client-email" name="email" type="email" value="{email_val}" class="input-field" required></div>
                <div class="form-group"><label for="client-esim">eSIM</label><input id="client-esim" name="esim" value="{esim_val}" placeholder="ESIM-83921" class="input-field" required></div>
                <div class="form-group"><label for="client-package">Pacote</label><select id="client-package" name="pacote" class="input-field" required>{pkg_options}</select></div>
                <div class="form-group"><label for="client-status">Status</label><select id="client-status" name="status" class="input-field">{status_options}</select></div>
                <div class="form-actions">
                    <button class="btn btn-primary" type="submit">{submit_label}</button>
                    {cancel_edit}
                </div>
            </form>
        </section>

        <section class="card">
            <h2>Consultar cliente e destino</h2>
            <form data-form="client-consult" class="stack-form">
                <label for="search-id">ID do cliente</label>
                <input id="search-id" name="id" type="number" min="1" value="{query}" class="input-field" required>
                <label for="origin">Código da origem (opcional para rota no Grafo)</label>
                <input id="origin" name="origem" value="{origin_code}" placeholder="BR" maxlength="3" class="input-field" autocorrect="off" autocapitalize="none" spellcheck="false">
                <label for="destination">Código do destino (opcional)</label>
                <input id="destination" name="destino" value="{destination}" placeholder="IT" maxlength="3" class="input-field" autocorrect="off" autocapitalize="none" spellcheck="false">
                <button class="btn btn-primary" type="submit">Consultar</button>
            </form>
            {found_html}
            {integrated_html}
        </section>
    </div>

    <section class="card">
        <h2>Recomendar pacote pelo roteiro</h2>
        <p class="text-muted">Consulte os países da viagem e associe o pacote recomendado ao cliente e seu eSIM.</p>
        <form data-form="client-itinerary" class="stack-form">
            <label for="itinerary-id">ID do cliente</label>
            <input id="itinerary-id" name="id" type="number" min="1" value="{query}" class="input-field" required>
            <label for="itinerary">Países separados por vírgula</label>
            <input id="itinerary" name="roteiro" value="{itinerary}" placeholder="PT, ES, FR, IT" class="input-field" required>
            <button class="btn btn-primary" type="submit">Analisar roteiro</button>
        </form>
        {rec_html}
    </section>

    <section class="card">
        <h2>Instrumentação da Árvore B</h2>
        <div class="hero-stats">
            <div class="stat-box"><span class="stat-value">{total_keys}</span><span class="stat-label">Clientes</span></div>
            <div class="stat-box"><span class="stat-value">{height}</span><span class="stat-label">Altura</span></div>
            <div class="stat-box"><span class="stat-value">{total_nodes}</span><span class="stat-label">Nós</span></div>
        </div>
        <p style="margin-top:12px;">Máximo de {node_size} chaves por nó · Chaves na raiz: {root_keys_str}</p>
    </section>

    <section class="card">
        <h2>Clientes cadastrados ({total_keys})</h2>
        <div class="table-responsive">
            <table class="data-table">
                <thead><tr><th>ID</th><th>Nome</th><th>E-mail</th><th>eSIM</th><th>Pacote</th><th>Status</th><th>Ações</th></tr></thead>
                <tbody>{table_rows}</tbody>
            </table>
        </div>
        <nav aria-label="Paginação de clientes" style="display:flex;align-items:center;gap:12px;margin-top:14px;">
            {prev_btn}
            <span>Página {page} de {pages}</span>
            {next_btn}
        </nav>
    </section>
</div>"##,
        error_html = error_html,
        form_title = form_title,
        form_attr = form_attr,
        id_val = id_val,
        name_val = escape_html(name_val),
        email_val = escape_html(email_val),
        esim_val = escape_html(esim_val),
        readonly_attr = readonly_attr,
        pkg_options = pkg_options,
        status_options = status_options,
        submit_label = submit_label,
        cancel_edit = cancel_edit,
        query = escape_html(query),
        origin_code = escape_html(origin_code),
        destination = escape_html(destination),
        found_html = found_html,
        integrated_html = integrated_html,
        itinerary = escape_html(itinerary),
        rec_html = rec_html,
        total_keys = metrics.total_keys,
        height = metrics.height,
        total_nodes = metrics.total_nodes,
        node_size = metrics.node_size,
        root_keys_str = escape_html(&root_keys_str),
        table_rows = table_rows,
        prev_btn = prev_btn,
        page = page,
        pages = pages,
        next_btn = next_btn,
    )
}
