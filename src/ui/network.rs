use crate::models::graph::GraphMetrics;
use crate::models::network_service::{
    ConnectionView, IntegratedConnectivityResult, RouteView, TraversalView, VertexView,
};
use crate::ui::{escape_html, format_latency};
use std::collections::{BTreeMap, BTreeSet};

pub enum NetworkAlgoResult {
    Dijkstra(RouteView),
    Traversal(TraversalView),
}

pub struct EditingEdge {
    pub origin: String,
    pub destination: String,
    pub latency: f64,
}

fn preset_coord(code: &str) -> Option<(f64, f64)> {
    match code {
        "BR" => Some((270.0, 65.0)),
        "US" => Some((590.0, 65.0)),
        "PT" => Some((270.0, 205.0)),
        "CA" => Some((590.0, 205.0)),
        "ES" => Some((145.0, 340.0)),
        "FR" => Some((375.0, 340.0)),
        "JP" => Some((590.0, 340.0)),
        "IT" => Some((375.0, 465.0)),
        _ => None,
    }
}

pub fn render_graph_svg(
    vertices: &[VertexView],
    edges: &[ConnectionView],
    hub_vertices: &[String],
    highlight_path: &[String],
    highlight_order: &[String],
    zoom_level: u32,
) -> String {
    const WIDTH: f64 = 860.0;
    const HEIGHT: f64 = 520.0;

    let mut positions: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    let mut extras = Vec::new();
    for v in vertices {
        if let Some(pos) = preset_coord(&v.code) {
            positions.insert(v.code.clone(), pos);
        } else {
            extras.push(v.code.clone());
        }
    }

    let extra_len = extras.len().max(1);
    for (idx, code) in extras.into_iter().enumerate() {
        let angle =
            (std::f64::consts::PI * 2.0 * idx as f64) / extra_len as f64 - std::f64::consts::FRAC_PI_4;
        positions.insert(
            code,
            (
                (WIDTH / 2.0 + 275.0 * angle.cos()).round(),
                (HEIGHT / 2.0 + 150.0 * angle.sin()).round(),
            ),
        );
    }

    let mut highlighted_edges: BTreeSet<(String, String)> = BTreeSet::new();
    for pair in highlight_path.windows(2) {
        let (a, b) = if pair[0] < pair[1] {
            (pair[0].clone(), pair[1].clone())
        } else {
            (pair[1].clone(), pair[0].clone())
        };
        highlighted_edges.insert((a, b));
    }

    let mut active_nodes: BTreeSet<&str> = BTreeSet::new();
    for code in highlight_path {
        active_nodes.insert(code.as_str());
    }
    for code in highlight_order {
        active_nodes.insert(code.as_str());
    }

    let mut edge_layer = String::new();
    let mut label_layer = String::new();
    for e in edges {
        let (Some(&(x1, y1)), Some(&(x2, y2))) =
            (positions.get(&e.origin), positions.get(&e.destination))
        else {
            continue;
        };
        let key = if e.origin < e.destination {
            (e.origin.clone(), e.destination.clone())
        } else {
            (e.destination.clone(), e.origin.clone())
        };
        let is_hl = highlighted_edges.contains(&key);
        let edge_cls = if is_hl {
            "graph-edge is-highlighted"
        } else {
            "graph-edge"
        };
        let bg_cls = if is_hl {
            "graph-weight-bg is-highlighted"
        } else {
            "graph-weight-bg"
        };
        let txt_cls = if is_hl {
            "graph-weight-text is-highlighted"
        } else {
            "graph-weight-text"
        };

        edge_layer.push_str(&format!(
            r##"<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" class="{edge_cls}"/>"##
        ));

        let mx = (x1 + x2) / 2.0;
        let my = (y1 + y2) / 2.0;
        label_layer.push_str(&format!(
            r##"<rect x="{bx}" y="{by}" width="48" height="22" rx="11" class="{bg_cls}"/>"##,
            bx = mx - 24.0,
            by = my - 11.0,
        ));
        label_layer.push_str(&format!(
            r##"<text x="{mx}" y="{ty}" text-anchor="middle" class="{txt_cls}">{lat}ms</text>"##,
            ty = my + 4.0,
            lat = format_latency(e.latency),
        ));
    }

    let mut node_layer = String::new();
    for v in vertices {
        let Some(&(px, py)) = positions.get(&v.code) else {
            continue;
        };
        let in_path = highlight_path.contains(&v.code);
        let in_visited = active_nodes.contains(v.code.as_str());
        let is_hub = hub_vertices.contains(&v.code);

        let mut circle_cls = "graph-node".to_string();
        if in_path {
            circle_cls.push_str(" is-path");
        } else if in_visited {
            circle_cls.push_str(" is-visited");
        } else if is_hub {
            circle_cls.push_str(" is-hub");
        }

        let code_cls = if in_path || in_visited {
            "graph-node-code is-active"
        } else {
            "graph-node-code"
        };

        let step_badge = if let Some(order_idx) = highlight_order.iter().position(|c| c == &v.code) {
            format!(
                r##"<circle cx="{cx}" cy="{cy}" r="10" class="graph-step-badge"/><text x="{cx}" y="{ty}" text-anchor="middle" class="graph-step-text">{num}</text>"##,
                cx = px + 21.0,
                cy = py - 21.0,
                ty = py - 17.0,
                num = order_idx + 1,
            )
        } else {
            String::new()
        };

        node_layer.push_str(&format!(
            r##"<g class="graph-node-group" tabindex="0" role="button" data-action="inspect-node" data-code="{code}" aria-label="{country} ({code}), grau {deg}">
                <circle cx="{px}" cy="{py}" r="26" class="{circle_cls}"/>
                <text x="{px}" y="{cy}" text-anchor="middle" class="{code_cls}">{code}</text>
                <text x="{px}" y="{ny}" text-anchor="middle" class="graph-node-label">{country}</text>
                {step_badge}
            </g>"##,
            code = escape_html(&v.code),
            country = escape_html(&v.country),
            deg = v.degree,
            px = px,
            py = py,
            cy = py + 4.0,
            ny = py + 42.0,
            circle_cls = circle_cls,
            code_cls = code_cls,
            step_badge = step_badge,
        ));
    }

    format!(
        r##"<svg viewBox="0 0 860 520" class="graph-svg" style="width:{zoom}%;" role="img" aria-label="Diagrama interativo da rede internacional GlobalSIM">
            <g>{edge_layer}</g>
            <g>{label_layer}</g>
            <g>{node_layer}</g>
        </svg>"##,
        zoom = zoom_level,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn render_network(
    vertices: &[VertexView],
    connections: &[ConnectionView],
    metrics: &GraphMetrics,
    algo: &str,
    origin: &str,
    destination: &str,
    algo_result: Option<&NetworkAlgoResult>,
    algo_error: Option<&str>,
    client_id: &str,
    consulta_origem: &str,
    consulta_destino: &str,
    integrated_result: Option<&IntegratedConnectivityResult>,
    integrated_error: Option<&str>,
    editing_edge: Option<&EditingEdge>,
    zoom_level: u32,
    selected_node_status: Option<&str>,
) -> String {
    let mut origin_options = String::new();
    let mut dest_options = String::new();
    let sel_orig = if consulta_origem.is_empty() {
        "BR"
    } else {
        consulta_origem
    };
    let sel_dest = if consulta_destino.is_empty() {
        "IT"
    } else {
        consulta_destino
    };

    for v in vertices {
        let s1 = if v.code == sel_orig { " selected" } else { "" };
        origin_options.push_str(&format!(
            r##"<option value="{c}"{s1}>{c} · {n}</option>"##,
            c = escape_html(&v.code),
            n = escape_html(&v.country)
        ));
        let s2 = if v.code == sel_dest { " selected" } else { "" };
        dest_options.push_str(&format!(
            r##"<option value="{c}"{s2}>{c} · {n}</option>"##,
            c = escape_html(&v.code),
            n = escape_html(&v.country)
        ));
    }

    let integrated_clear = if integrated_result.is_some() || integrated_error.is_some() {
        r##"<a href="#/rede" class="btn btn-outline">Limpar</a>"##
    } else {
        ""
    };

    let integrated_box = if let Some(err) = integrated_error {
        format!(
            r##"<div class="result-box result-error" role="alert"><p>{}</p></div>"##,
            escape_html(err)
        )
    } else if let Some(ir) = integrated_result {
        let ok = ir.base.can_connect && ir.route.found;
        let box_cls = if ok {
            "result-success"
        } else if ir.base.compatibility_status == "warning" {
            "result-warning"
        } else {
            "result-error"
        };
        let pill_cls = if ok {
            "status-ok"
        } else if ir.base.compatibility_status == "warning" {
            "status-warning"
        } else {
            "status-fail"
        };
        let pill_lbl = if ok {
            "CONEXÃO LIBERADA"
        } else {
            "VERIFICAR PENDÊNCIAS"
        };
        let pkg_li = ir
            .base
            .package
            .as_ref()
            .map(|p| {
                format!(
                    "<li><strong>Pacote:</strong> {} · {} · {}</li>",
                    escape_html(&p.name),
                    escape_html(&p.data),
                    escape_html(&p.validity)
                )
            })
            .unwrap_or_default();

        let dest_li = if let Some(c) = &ir.base.country {
            format!(
                "<li><strong>Destino:</strong> {} — Cobertura: <strong>Disponível</strong> ({} · {})</li>",
                escape_html(&c.country),
                escape_html(&c.tech),
                escape_html(&c.provider),
            )
        } else {
            format!(
                "<li><strong>Destino:</strong> {} — Cobertura: <strong>Indisponível</strong></li>",
                escape_html(&ir.route.destination)
            )
        };

        let route_html = if ir.route.found {
            let segs: String = ir
                .route
                .segments
                .iter()
                .map(|s| {
                    format!(
                        r##"<span class="route-pill">{} → {} ({} ms)</span>"##,
                        escape_html(&s.origin),
                        escape_html(&s.destination),
                        format_latency(s.latency)
                    )
                })
                .collect();
            let segs_div = if segs.is_empty() {
                String::new()
            } else {
                format!(r##"<div class="route-segments">{}</div>"##, segs)
            };
            format!(
                r##"<div class="route-summary">
                    <p><strong>Melhor rota (Dijkstra):</strong> {label}</p>
                    <p><strong>Latência estimada:</strong> <span class="metric-tag">{lat} ms</span> · <strong>Saltos:</strong> {hops}</p>
                    {segs_div}
                </div>"##,
                label = escape_html(&ir.route.route_label),
                lat = format_latency(ir.route.total_latency.unwrap_or(0.0)),
                hops = ir.route.hops.unwrap_or(0),
            )
        } else {
            format!(
                r##"<p class="text-danger"><strong>Rota indisponível:</strong> não há caminho conectando {} até {} no grafo atual.</p>"##,
                escape_html(&ir.origin_code),
                escape_html(&ir.route.destination),
            )
        };

        format!(
            r##"<div class="result-box {box_cls}">
                <div class="result-header">
                    <strong>CONSULTA DE CONECTIVIDADE</strong>
                    <span class="status-pill {pill_cls}">{pill_lbl}</span>
                </div>
                <ul class="result-list">
                    <li><strong>Cliente:</strong> {cname} (#{cid})</li>
                    <li><strong>eSIM:</strong> {esim} · <strong>Status:</strong> {cstatus}</li>
                    {pkg_li}
                    {dest_li}
                    <li><strong>Compatibilidade:</strong> {compat_msg}</li>
                </ul>
                {route_html}
                <p class="text-muted" style="margin-top:10px;margin-bottom:0;">Comparações: Árvore B {tc} · Tabela Hash {hc} · Grafo {gc}</p>
            </div>"##,
            cname = escape_html(&ir.base.client.name),
            cid = ir.base.client.id,
            esim = escape_html(&ir.base.client.esim),
            cstatus = escape_html(&ir.base.client.status),
            compat_msg = escape_html(&ir.base.compatibility_message),
            tc = ir.base.tree_comparisons,
            hc = ir.hash_comparisons,
            gc = ir.graph_comparisons,
        )
    } else {
        String::new()
    };

    let algo_orig_sel = if origin.is_empty() { "BR" } else { origin };
    let algo_dest_sel = if !destination.is_empty() {
        destination
    } else if algo == "dijkstra" && origin.is_empty() {
        "IT"
    } else {
        ""
    };

    let mut algo_orig_opts = String::new();
    let mut algo_dest_opts = r##"<option value="">Percorrer componente inteiro</option>"##.to_string();
    for v in vertices {
        let s1 = if v.code == algo_orig_sel {
            " selected"
        } else {
            ""
        };
        algo_orig_opts.push_str(&format!(
            r##"<option value="{c}"{s1}>{c} · {n}</option>"##,
            c = escape_html(&v.code),
            n = escape_html(&v.country)
        ));
        let s2 = if v.code == algo_dest_sel {
            " selected"
        } else {
            ""
        };
        algo_dest_opts.push_str(&format!(
            r##"<option value="{c}"{s2}>{c} · {n}</option>"##,
            c = escape_html(&v.code),
            n = escape_html(&v.country)
        ));
    }

    let algo_box = if let Some(err) = algo_error {
        format!(
            r##"<div class="result-box result-error" role="alert"><p>{}</p></div>"##,
            escape_html(err)
        )
    } else if let Some(res) = algo_result {
        match res {
            NetworkAlgoResult::Dijkstra(d) => {
                let cls = if d.found {
                    "result-info"
                } else {
                    "result-error"
                };
                let body = if d.found {
                    let segs: String = d
                        .segments
                        .iter()
                        .map(|s| {
                            format!(
                                r##"<span class="route-pill">{} → {} ({} ms)</span>"##,
                                escape_html(&s.origin),
                                escape_html(&s.destination),
                                format_latency(s.latency)
                            )
                        })
                        .collect();
                    let segs_div = if segs.is_empty() {
                        String::new()
                    } else {
                        format!(r##"<div class="route-segments">{}</div>"##, segs)
                    };
                    format!(
                        r##"<p><strong>Melhor rota:</strong> {label}</p>
                        <p><strong>Latência total:</strong> {lat} ms · <strong>Saltos:</strong> {hops}</p>
                        <p><strong>Ordem de fechamento:</strong> {visited}</p>
                        {segs_div}"##,
                        label = escape_html(&d.route_label),
                        lat = format_latency(d.total_latency.unwrap_or(0.0)),
                        hops = d.hops.unwrap_or(0),
                        visited = escape_html(&d.visited_order.join(" → ")),
                    )
                } else {
                    format!(
                        r##"<p>Não existe caminho entre <strong>{}</strong> e <strong>{}</strong>.</p>"##,
                        escape_html(&d.origin),
                        escape_html(&d.destination)
                    )
                };
                format!(
                    r##"<div class="result-box {cls}"><div class="result-header"><strong>Resultado — Dijkstra</strong><span class="metric-tag">Comparações: {comps}</span></div>{body}</div>"##,
                    comps = d.comparisons
                )
            }
            NetworkAlgoResult::Traversal(t) => {
                let cls = if t.found {
                    "result-info"
                } else {
                    "result-error"
                };
                let target_line = if let Some(tgt) = &t.target {
                    if t.found {
                        format!(
                            r##"<p><strong>Caminho encontrado até {}:</strong> {} ({} saltos)</p>"##,
                            escape_html(tgt),
                            escape_html(&t.path.join(" → ")),
                            t.hops.unwrap_or(0)
                        )
                    } else {
                        format!(
                            r##"<p class="text-danger">O vértice <strong>{}</strong> não é alcançável a partir de {}.</p>"##,
                            escape_html(tgt),
                            escape_html(&t.origin)
                        )
                    }
                } else {
                    String::new()
                };
                format!(
                    r##"<div class="result-box {cls}">
                        <div class="result-header"><strong>Resultado — {algo_name}</strong><span class="metric-tag">Comparações: {comps}</span></div>
                        <p><strong>Ordem de visita ({len} vértices):</strong> {order}</p>
                        {target_line}
                    </div>"##,
                    algo_name = escape_html(&t.algorithm),
                    comps = t.comparisons,
                    len = t.order.len(),
                    order = escape_html(&t.order.join(" → ")),
                )
            }
        }
    } else {
        String::new()
    };

    let (active_path, active_order): (Vec<String>, Vec<String>) =
        if let Some(ir) = integrated_result {
            if ir.route.found {
                (ir.route.path.clone(), ir.route.visited_order.clone())
            } else {
                (Vec::new(), Vec::new())
            }
        } else if let Some(res) = algo_result {
            match res {
                NetworkAlgoResult::Dijkstra(d) => (d.path.clone(), d.visited_order.clone()),
                NetworkAlgoResult::Traversal(t) => (t.path.clone(), t.order.clone()),
            }
        } else {
            (Vec::new(), Vec::new())
        };

    let svg_html = render_graph_svg(
        vertices,
        connections,
        &metrics.hub_vertices,
        &active_path,
        &active_order,
        zoom_level,
    );

    let edge_form_heading = if editing_edge.is_some() {
        "Editar Latência da Conexão"
    } else {
        "Adicionar Conexão no Grafo"
    };
    let edge_form_attr = if editing_edge.is_some() {
        r##"data-form="edge-update""##
    } else {
        r##"data-form="edge-create""##
    };

    let edge_origin_field = if let Some(ed) = editing_edge {
        format!(
            r##"<input type="text" id="edge-origin" name="origin" value="{}" class="input-field" readonly>"##,
            escape_html(&ed.origin)
        )
    } else {
        let opts: String = vertices
            .iter()
            .map(|v| {
                format!(
                    r##"<option value="{c}">{c} · {n}</option>"##,
                    c = escape_html(&v.code),
                    n = escape_html(&v.country)
                )
            })
            .collect();
        format!(
            r##"<select id="edge-origin" name="origin" class="input-field" required>{opts}</select>"##
        )
    };

    let edge_dest_field = if let Some(ed) = editing_edge {
        format!(
            r##"<input type="text" id="edge-destination" name="destination" value="{}" class="input-field" readonly>"##,
            escape_html(&ed.destination)
        )
    } else {
        let opts: String = vertices
            .iter()
            .map(|v| {
                let s = if v.code == "IT" { " selected" } else { "" };
                format!(
                    r##"<option value="{c}"{s}>{c} · {n}</option>"##,
                    c = escape_html(&v.code),
                    n = escape_html(&v.country)
                )
            })
            .collect();
        format!(
            r##"<select id="edge-destination" name="destination" class="input-field" required>{opts}</select>"##
        )
    };

    let edge_lat_val = editing_edge
        .map(|e| format_latency(e.latency))
        .unwrap_or_default();
    let edge_submit_lbl = if editing_edge.is_some() {
        "Salvar Nova Latência"
    } else {
        "Cadastrar Conexão"
    };
    let edge_cancel_btn = if editing_edge.is_some() {
        r##"<a href="#/rede" class="btn btn-outline">Cancelar Edição</a>"##
    } else {
        ""
    };

    let edges_table = if connections.is_empty() {
        r##"<p class="text-muted">Nenhuma conexão cadastrada no grafo.</p>"##.to_string()
    } else {
        let mut rows = String::new();
        for e in connections {
            rows.push_str(&format!(
                r##"<tr>
                    <th scope="row"><span class="code-pill">{orig}</span> {orig_name}</th>
                    <td><span class="code-pill">{dest}</span> {dest_name}</td>
                    <td><strong>{lat} ms</strong></td>
                    <td class="actions-cell">
                        <a href="#/rede?editar_origem={orig}&editar_destino={dest}" class="btn-sm btn-edit">Editar</a>
                        <button type="button" class="btn-sm btn-delete" data-action="delete-edge" data-origin="{orig}" data-destination="{dest}">Remover</button>
                    </td>
                </tr>"##,
                orig = escape_html(&e.origin),
                orig_name = escape_html(&e.origin_name),
                dest = escape_html(&e.destination),
                dest_name = escape_html(&e.destination_name),
                lat = format_latency(e.latency),
            ));
        }
        format!(
            r##"<div tabindex="0" role="region" aria-labelledby="edges-table-heading" class="table-responsive">
                <table class="data-table">
                    <thead>
                        <tr><th scope="col">Origem</th><th scope="col">Destino</th><th scope="col">Latência</th><th scope="col">Ações</th></tr>
                    </thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>"##
        )
    };

    let mut adj_cards = String::new();
    for v in vertices {
        let nbs = if v.neighbors.is_empty() {
            r##"<span class="null-node">Sem conexões diretas</span>"##.to_string()
        } else {
            v.neighbors
                .iter()
                .map(|nb| {
                    format!(
                        r##"<span class="route-pill">→ {} ({} ms)</span>"##,
                        escape_html(&nb.code),
                        format_latency(nb.latency)
                    )
                })
                .collect()
        };
        adj_cards.push_str(&format!(
            r##"<div class="adjacency-card">
                <div class="adjacency-header">
                    <strong><span class="code-pill">{code}</span> {country}</strong>
                    <span class="ok-tag">Grau {deg}</span>
                </div>
                <div class="adjacency-neighbors">{nbs}</div>
            </div>"##,
            code = escape_html(&v.code),
            country = escape_html(&v.country),
            deg = v.degree,
        ));
    }

    let hubs_str = if metrics.hub_vertices.is_empty() {
        "—".to_string()
    } else {
        metrics.hub_vertices.join(", ")
    };

    let node_status_text = selected_node_status.unwrap_or(
        "Clique ou pressione Enter sobre qualquer país do grafo para ver seu grau e conexões diretas.",
    );

    format!(
        r##"<div class="network-page">
    <section class="hero-banner">
        <div>
            <h1>Rede Internacional &amp; Rotas (Grafo)</h1>
            <p>Explore o grafo ponderado por latência (ms), execute <strong>BFS</strong>, <strong>DFS</strong> e <strong>Dijkstra</strong> e faça a consulta integrada das 3 estruturas.</p>
        </div>
        <div class="hero-stats">
            <div class="stat-box"><span class="stat-value">{tv}</span><span class="stat-label">Países (|V|)</span></div>
            <div class="stat-box"><span class="stat-value">{te}</span><span class="stat-label">Conexões (|E|)</span></div>
        </div>
    </section>

    <div class="grid-2col">
        <section class="card">
            <h2 id="integrated-heading">Consulta Final Integrada</h2>
            <p class="text-muted">Valida cliente (Árvore B), cobertura (Tabela Hash), pacote e rota de menor latência (Dijkstra).</p>
            <form data-form="network-integrated" class="stack-form" aria-labelledby="integrated-heading">
                <div class="form-group">
                    <label for="consulta-cliente-id">ID do cliente</label>
                    <input type="text" inputmode="numeric" pattern="\d+" id="consulta-cliente-id" name="cliente_id" value="{client_id}" placeholder="Ex: 10001" class="input-field" required>
                </div>
                <div class="form-row-2">
                    <div class="form-group"><label for="consulta-origem">País de origem</label><select id="consulta-origem" name="consulta_origem" class="input-field" required>{origin_options}</select></div>
                    <div class="form-group"><label for="consulta-destino">País de destino</label><select id="consulta-destino" name="consulta_destino" class="input-field" required>{dest_options}</select></div>
                </div>
                <div class="form-actions">
                    <button type="submit" class="btn btn-primary">Executar Consulta Completa</button>
                    {integrated_clear}
                </div>
            </form>
            {integrated_box}
        </section>

        <section class="card">
            <h2 id="algo-heading">Algoritmos do Grafo</h2>
            <p class="text-muted">Compare os percursos BFS e DFS ou calcule o caminho mínimo com Dijkstra.</p>
            <form data-form="network-algo" class="stack-form" aria-labelledby="algo-heading">
                <fieldset class="algo-fieldset">
                    <legend>Escolha o algoritmo</legend>
                    <div class="radio-pills">
                        <label class="radio-pill" for="algo-dijkstra"><input type="radio" id="algo-dijkstra" name="algoritmo" value="dijkstra" {chk_dijk}><span>Dijkstra (Menor latência)</span></label>
                        <label class="radio-pill" for="algo-bfs"><input type="radio" id="algo-bfs" name="algoritmo" value="bfs" {chk_bfs}><span>BFS (Largura)</span></label>
                        <label class="radio-pill" for="algo-dfs"><input type="radio" id="algo-dfs" name="algoritmo" value="dfs" {chk_dfs}><span>DFS (Profundidade)</span></label>
                    </div>
                </fieldset>
                <div class="form-row-2">
                    <div class="form-group"><label for="algo-origem">Vértice inicial (Origem)</label><select id="algo-origem" name="origem" class="input-field" required>{algo_orig_opts}</select></div>
                    <div class="form-group"><label for="algo-destino">Destino (opcional em BFS/DFS)</label><select id="algo-destino" name="destino" class="input-field">{algo_dest_opts}</select></div>
                </div>
                <button type="submit" class="btn btn-primary">Executar Algoritmo</button>
            </form>
            {algo_box}
        </section>
    </div>

    <section class="card">
        <div class="card-title-row">
            <h2>Visualização da Rede Internacional</h2>
            <div class="graph-toolbar">
                <div class="graph-legend" aria-label="Legenda do grafo">
                    <span class="legend-item"><i class="legend-dot dot-default"></i>País</span>
                    <span class="legend-item"><i class="legend-dot dot-hub"></i>Hub principal</span>
                    <span class="legend-item"><i class="legend-dot dot-visited"></i>Visitado</span>
                    <span class="legend-item"><i class="legend-dot dot-path"></i>Melhor rota / Caminho</span>
                </div>
                <div class="graph-zoom-controls" role="group" aria-label="Controles de zoom do grafo">
                    <button type="button" class="btn-sm btn-outline" data-action="graph-zoom-out" aria-label="Diminuir zoom do grafo">-</button>
                    <button type="button" class="btn-sm btn-outline" data-action="graph-zoom-reset" aria-label="Restaurar zoom padrão">{zoom_level}%</button>
                    <button type="button" class="btn-sm btn-outline" data-action="graph-zoom-in" aria-label="Aumentar zoom do grafo">+</button>
                </div>
            </div>
        </div>
        <div id="graph-canvas" class="graph-stage" tabindex="0" role="region" aria-label="Área de visualização do grafo">{svg_html}</div>
        <p id="graph-node-status" class="graph-node-status" role="status" aria-live="polite">{node_status_text}</p>
    </section>

    <div class="grid-2col">
        <section class="card">
            <h2 id="edge-form-heading">{edge_form_heading}</h2>
            <p class="text-muted">Todas as alterações atualizam o grafo em memória e são persistidas no <code>localStorage</code>.</p>
            <form {edge_form_attr} class="stack-form" aria-labelledby="edge-form-heading">
                <div class="form-row-2">
                    <div class="form-group"><label for="edge-origin">País A (Origem)</label>{edge_origin_field}</div>
                    <div class="form-group"><label for="edge-destination">País B (Destino)</label>{edge_dest_field}</div>
                </div>
                <div class="form-group">
                    <label for="edge-latency">Latência simulada (ms)</label>
                    <input type="number" step="any" min="1" id="edge-latency" name="latency" value="{edge_lat_val}" placeholder="Ex: 45" class="input-field" required>
                </div>
                <div class="form-actions">
                    <button type="submit" class="btn btn-primary">{edge_submit_lbl}</button>
                    {edge_cancel_btn}
                </div>
            </form>
        </section>

        <section class="card">
            <h2 id="edges-table-heading">Conexões Ativas ({conn_len})</h2>
            {edges_table}
        </section>
    </div>

    <section class="card">
        <div class="card-title-row">
            <h2>Instrumentação do Grafo &amp; Lista de Adjacência</h2>
            <span class="badge-diff">Análise da Rede</span>
        </div>
        <div class="metrics-grid">
            <div class="metric-card"><span class="metric-title">Vértices (|V|)</span><strong class="metric-number">{tv} países</strong></div>
            <div class="metric-card"><span class="metric-title">Arestas (|E|)</span><strong class="metric-number">{te} links</strong></div>
            <div class="metric-card"><span class="metric-title">Grau Médio</span><strong class="metric-number">{avg_deg:.2}</strong></div>
            <div class="metric-card"><span class="metric-title">Densidade</span><strong class="metric-number">{density:.2}</strong></div>
            <div class="metric-card"><span class="metric-title">Hub(s) Estratégico(s)</span><strong class="metric-number">{hubs_str}</strong></div>
            <div class="metric-card"><span class="metric-title">Componentes Conexos</span><strong class="metric-number">{comp_cnt}</strong></div>
        </div>
        <h3>Lista de Adjacência em Memória</h3>
        <div class="adjacency-grid">{adj_cards}</div>
    </section>
</div>"##,
        tv = metrics.total_vertices,
        te = metrics.total_edges,
        client_id = escape_html(client_id),
        chk_dijk = if algo == "dijkstra" { "checked" } else { "" },
        chk_bfs = if algo == "bfs" { "checked" } else { "" },
        chk_dfs = if algo == "dfs" { "checked" } else { "" },
        zoom_level = zoom_level,
        node_status_text = escape_html(node_status_text),
        conn_len = connections.len(),
        avg_deg = metrics.avg_degree,
        density = metrics.density,
        hubs_str = escape_html(&hubs_str),
        comp_cnt = metrics.components_count,
    )
}
