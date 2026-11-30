use crate::models::client_service::{ClientService, DEFAULT_CLIENTS_JSON};
use crate::models::country::{CountryService, DEFAULT_COUNTRIES_JSON};
use crate::models::network_service::{NetworkService, DEFAULT_NETWORK_JSON};
use crate::storage;
use crate::ui::admin::render_admin;
use crate::ui::clients::render_clients;
use crate::ui::coverage::render_coverage;
use crate::ui::escape_html;
use crate::ui::home::{render_credits, render_home};
use crate::ui::network::{render_network, EditingEdge, NetworkAlgoResult};
use std::collections::BTreeMap;

const STORAGE_COUNTRIES_KEY: &str = "globalsim_countries_v1";
const STORAGE_CLIENTS_KEY: &str = "globalsim_clients_v1";
const STORAGE_NETWORK_KEY: &str = "globalsim_network_v1";

#[derive(Clone, Debug)]
pub struct FlashMessage {
    pub category: String,
    pub text: String,
}

pub struct AppState {
    pub countries: CountryService,
    pub clients: ClientService,
    pub network: NetworkService,
    pub flash: Option<FlashMessage>,
    pub active_step: usize,
    pub graph_zoom: u32,
    pub selected_node_status: Option<String>,
}

impl AppState {
    pub fn load_from_storage() -> Self {
        let countries_raw = storage::get_item(STORAGE_COUNTRIES_KEY);
        let mut countries = CountryService::new(countries_raw.as_deref(), 11)
            .unwrap_or_else(|_| CountryService::new(Some(DEFAULT_COUNTRIES_JSON), 11).unwrap());

        let clients_raw = storage::get_item(STORAGE_CLIENTS_KEY);
        let clients = ClientService::new(clients_raw.as_deref())
            .unwrap_or_else(|_| ClientService::new(Some(DEFAULT_CLIENTS_JSON)).unwrap());

        let network_raw = storage::get_item(STORAGE_NETWORK_KEY);
        let network = NetworkService::new(network_raw.as_deref(), &mut countries)
            .unwrap_or_else(|_| {
                NetworkService::new(Some(DEFAULT_NETWORK_JSON), &mut countries).unwrap()
            });

        Self {
            countries,
            clients,
            network,
            flash: None,
            active_step: 0,
            graph_zoom: 92,
            selected_node_status: None,
        }
    }

    pub fn save_countries(&self) {
        storage::set_item(STORAGE_COUNTRIES_KEY, &self.countries.to_json());
    }

    pub fn save_clients(&self) {
        storage::set_item(STORAGE_CLIENTS_KEY, &self.clients.to_json());
    }

    pub fn save_network(&self) {
        storage::set_item(STORAGE_NETWORK_KEY, &self.network.to_json());
    }

    pub fn reset_all(&mut self) {
        storage::remove_item(STORAGE_COUNTRIES_KEY);
        storage::remove_item(STORAGE_CLIENTS_KEY);
        storage::remove_item(STORAGE_NETWORK_KEY);
        self.countries = CountryService::new(Some(DEFAULT_COUNTRIES_JSON), 11).unwrap();
        self.clients = ClientService::new(Some(DEFAULT_CLIENTS_JSON)).unwrap();
        self.network =
            NetworkService::new(Some(DEFAULT_NETWORK_JSON), &mut self.countries).unwrap();
        self.selected_node_status = None;
        self.set_flash("success", "Dados padrão restaurados com sucesso!");
    }

    pub fn set_flash(&mut self, category: &str, text: impl Into<String>) {
        self.flash = Some(FlashMessage {
            category: category.to_string(),
            text: text.into(),
        });
    }

    pub fn take_flash_html(&mut self) -> String {
        if let Some(msg) = self.flash.take() {
            format!(
                r##"<div class="alerts"><div class="alert alert-{}">{}</div></div>"##,
                escape_html(&msg.category),
                escape_html(&msg.text)
            )
        } else {
            String::new()
        }
    }

    pub fn parse_route(hash: &str) -> (&str, BTreeMap<String, String>) {
        let trimmed = hash.trim_start_matches('#');
        let (path, query) = match trimmed.split_once('?') {
            Some((p, q)) => (p, q),
            None => (trimmed, ""),
        };
        let normalized_path = if path.is_empty() { "/" } else { path };
        let mut params = BTreeMap::new();
        for pair in query.split('&') {
            if pair.is_empty() {
                continue;
            }
            let (k, v) = match pair.split_once('=') {
                Some((k, v)) => (url_decode(k), url_decode(v)),
                None => (url_decode(pair), String::new()),
            };
            params.insert(k, v);
        }
        (normalized_path, params)
    }

    pub fn render_route(&mut self, hash: &str) -> (String, String, Option<String>) {
        let (path, params) = Self::parse_route(hash);
        let flash_html = self.take_flash_html();

        let (page_html, map_json) = match path {
            "/cobertura" => {
                let query_code = params
                    .get("codigo")
                    .map(|s| s.trim().to_uppercase())
                    .unwrap_or_default();
                let itinerary_raw = params
                    .get("roteiro")
                    .map(|s| s.trim().to_uppercase())
                    .unwrap_or_default();

                let search_performed = !query_code.is_empty();
                let coverage_result = if search_performed {
                    self.countries.get_by_code(&query_code)
                } else {
                    None
                };
                let search_comparisons = self.countries.get_instrumentation().last_search_comparisons;

                let mut itinerary_result = None;
                let mut itinerary_route = None;
                if !itinerary_raw.is_empty() {
                    let rec = self.countries.recommend_package_for_itinerary(&itinerary_raw);
                    if rec.valid && rec.covered.len() >= 2 {
                        let stops: Vec<String> = rec.covered.iter().map(|c| c.code.clone()).collect();
                        itinerary_route = self
                            .network
                            .calculate_itinerary_latency(&stops, &mut self.countries)
                            .ok();
                    }
                    itinerary_result = Some(rec);
                }

                let countries = self.countries.list_all();
                let metrics = self.countries.get_instrumentation();
                let map_json = serde_json::to_string(&countries).ok();
                let html = render_coverage(
                    &countries,
                    &metrics,
                    &query_code,
                    search_performed,
                    coverage_result.as_ref(),
                    search_comparisons,
                    &itinerary_raw,
                    itinerary_result.as_ref(),
                    itinerary_route.as_ref(),
                );
                (html, map_json)
            }
            "/admin" => {
                let edit_code = params.get("editar").map(|s| s.trim()).unwrap_or("");
                let editing = if !edit_code.is_empty() {
                    self.countries.get_by_code(edit_code)
                } else {
                    None
                };
                let countries = self.countries.list_all();
                let metrics = self.countries.get_instrumentation();
                let map_json = serde_json::to_string(&countries).ok();
                let html = render_admin(&countries, editing.as_ref(), &metrics);
                (html, map_json)
            }
            "/clientes" => {
                let query = params.get("id").map(|s| s.trim().to_string()).unwrap_or_default();
                let origin_code = params
                    .get("origem")
                    .map(|s| s.trim().to_uppercase())
                    .unwrap_or_default();
                let destination = params
                    .get("destino")
                    .map(|s| s.trim().to_uppercase())
                    .unwrap_or_default();
                let itinerary = params
                    .get("roteiro")
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();

                let mut error: Option<String> = None;
                let mut editing = None;
                let mut found = None;
                let mut integrated = None;
                let mut integrated_route = None;
                let mut recommendation = None;
                let mut itinerary_route = None;
                let mut comparisons = 0;

                if let Some(edit_raw) = params.get("editar").filter(|s| !s.trim().is_empty()) {
                    match ClientService::parse_id(edit_raw)
                        .and_then(|id| self.clients.get_by_id(id).ok_or_else(|| "Cliente não encontrado para edição.".into()))
                    {
                        Ok(c) => editing = Some(c),
                        Err(e) => error = Some(e),
                    }
                }

                if !query.is_empty() {
                    match ClientService::parse_id(&query) {
                        Ok(cid) => {
                            let c_opt = self.clients.get_by_id(cid);
                            comparisons = self.clients.tree.last_search_comparisons;
                            if let Some(c) = c_opt {
                                found = Some(c);
                                if !destination.is_empty() {
                                    if !origin_code.is_empty() {
                                        match self.network.consult_integrated_connectivity(
                                            cid,
                                            &origin_code,
                                            &destination,
                                            &mut self.clients,
                                            &mut self.countries,
                                        ) {
                                            Ok(res) => {
                                                integrated = Some(res.base);
                                                integrated_route = Some((res.origin_code, res.route));
                                            }
                                            Err(e) => error = Some(e),
                                        }
                                    } else {
                                        match self.clients.consult_destination(
                                            cid,
                                            &destination,
                                            &mut self.countries,
                                        ) {
                                            Ok(res) => integrated = Some(res),
                                            Err(e) => error = Some(e),
                                        }
                                    }
                                }
                            } else {
                                error = Some("Cliente não encontrado.".into());
                            }
                        }
                        Err(e) => error = Some(e),
                    }
                }

                if !itinerary.is_empty() {
                    let rec = self.countries.recommend_package_for_itinerary(&itinerary);
                    if rec.valid && rec.covered.len() >= 2 {
                        let stops: Vec<String> = rec.covered.iter().map(|c| c.code.clone()).collect();
                        itinerary_route = self
                            .network
                            .calculate_itinerary_latency(&stops, &mut self.countries)
                            .ok();
                    }
                    recommendation = Some(rec);
                }

                let records = self.clients.list_all();
                let pages = (records.len() + 49).div_ceil(50).max(1);
                let req_page = params
                    .get("pagina")
                    .and_then(|p| p.parse::<usize>().ok())
                    .unwrap_or(1)
                    .max(1);
                let page = req_page.min(pages);
                let start = (page - 1) * 50;
                let end = (page * 50).min(records.len());
                let slice = &records[start..end];
                let metrics = self.clients.get_metrics();
                let packages = self.clients.packages.clone();

                let route_ref = integrated_route
                    .as_ref()
                    .map(|(o, r)| (o.as_str(), r));

                let html = render_clients(
                    slice,
                    page,
                    pages,
                    editing.as_ref(),
                    found.as_ref(),
                    integrated.as_ref(),
                    route_ref,
                    &query,
                    &origin_code,
                    &destination,
                    &itinerary,
                    recommendation.as_ref(),
                    itinerary_route.as_ref(),
                    error.as_deref(),
                    comparisons,
                    &metrics,
                    &packages,
                );
                (html, None)
            }
            "/rede" => {
                let algo_raw = params
                    .get("algoritmo")
                    .map(|s| s.trim().to_lowercase())
                    .unwrap_or_else(|| "dijkstra".into());
                let algo = match algo_raw.as_str() {
                    "bfs" | "dfs" | "dijkstra" => algo_raw,
                    _ => "dijkstra".into(),
                };
                let origin = params
                    .get("origem")
                    .map(|s| s.trim().to_uppercase())
                    .unwrap_or_default();
                let destination = params
                    .get("destino")
                    .map(|s| s.trim().to_uppercase())
                    .unwrap_or_default();

                let client_id = params
                    .get("cliente_id")
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                let consulta_origem = params
                    .get("consulta_origem")
                    .map(|s| s.trim().to_uppercase())
                    .unwrap_or_default();
                let consulta_destino = params
                    .get("consulta_destino")
                    .map(|s| s.trim().to_uppercase())
                    .unwrap_or_default();

                let edit_origin = params
                    .get("editar_origem")
                    .map(|s| s.trim().to_uppercase())
                    .unwrap_or_default();
                let edit_destination = params
                    .get("editar_destino")
                    .map(|s| s.trim().to_uppercase())
                    .unwrap_or_default();

                let editing_edge = if !edit_origin.is_empty() && !edit_destination.is_empty() {
                    self.network
                        .graph
                        .get_edge_latency(&edit_origin, &edit_destination)
                        .map(|latency| EditingEdge {
                            origin: edit_origin,
                            destination: edit_destination,
                            latency,
                        })
                } else {
                    None
                };

                let mut algo_result = None;
                let mut algo_error = None;
                if !origin.is_empty() {
                    let tgt = if destination.is_empty() {
                        None
                    } else {
                        Some(destination.as_str())
                    };
                    match algo.as_str() {
                        "bfs" => match self.network.run_bfs(&origin, tgt, &mut self.countries) {
                            Ok(r) => algo_result = Some(NetworkAlgoResult::Traversal(r)),
                            Err(e) => algo_error = Some(e),
                        },
                        "dfs" => match self.network.run_dfs(&origin, tgt, &mut self.countries) {
                            Ok(r) => algo_result = Some(NetworkAlgoResult::Traversal(r)),
                            Err(e) => algo_error = Some(e),
                        },
                        _ => {
                            if destination.is_empty() {
                                algo_error = Some(
                                    "Informe origem e destino para calcular a rota com Dijkstra."
                                        .into(),
                                );
                            } else {
                                match self.network.shortest_route(
                                    &origin,
                                    &destination,
                                    &mut self.countries,
                                ) {
                                    Ok(r) => algo_result = Some(NetworkAlgoResult::Dijkstra(r)),
                                    Err(e) => algo_error = Some(e),
                                }
                            }
                        }
                    }
                }

                let mut integrated_result = None;
                let mut integrated_error = None;
                if !client_id.is_empty() || !consulta_origem.is_empty() || !consulta_destino.is_empty() {
                    if client_id.is_empty() || consulta_origem.is_empty() || consulta_destino.is_empty() {
                        integrated_error = Some(
                            "Informe ID do cliente, país de origem e país de destino.".into(),
                        );
                    } else {
                        match ClientService::parse_id(&client_id).and_then(|cid| {
                            self.network.consult_integrated_connectivity(
                                cid,
                                &consulta_origem,
                                &consulta_destino,
                                &mut self.clients,
                                &mut self.countries,
                            )
                        }) {
                            Ok(res) => integrated_result = Some(res),
                            Err(e) => integrated_error = Some(e),
                        }
                    }
                }

                let vertices = self.network.list_vertices(&mut self.countries);
                let connections = self.network.list_connections(&mut self.countries);
                let metrics = self.network.get_instrumentation(&self.countries);

                let html = render_network(
                    &vertices,
                    &connections,
                    &metrics,
                    &algo,
                    &origin,
                    &destination,
                    algo_result.as_ref(),
                    algo_error.as_deref(),
                    &client_id,
                    &consulta_origem,
                    &consulta_destino,
                    integrated_result.as_ref(),
                    integrated_error.as_deref(),
                    editing_edge.as_ref(),
                    self.graph_zoom,
                    self.selected_node_status.as_deref(),
                );
                (html, None)
            }
            "/creditos" => (render_credits(), None),
            _ => {
                let countries_count = self.countries.get_instrumentation().size;
                let clients_count = self.clients.tree.len();
                let html = render_home(
                    countries_count,
                    clients_count,
                    &self.clients.packages,
                    self.active_step,
                );
                (html, None)
            }
        };

        (format!("{flash_html}{page_html}"), path.to_string(), map_json)
    }
}

pub fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(h1), Some(h2)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                    out.push((h1 << 4) | h2);
                    i += 3;
                    continue;
                }
                out.push(b'%');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b',' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
