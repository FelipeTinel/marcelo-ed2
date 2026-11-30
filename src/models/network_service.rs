use crate::models::client_service::{ClientService, DestinationConsultResult};
use crate::models::country::CountryService;
use crate::models::graph::{Graph, GraphEdge, GraphMetrics, ShortestItineraryResult};
use serde::{Deserialize, Serialize};

pub const DEFAULT_NETWORK_JSON: &str = include_str!("../../app/data/network.json");

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct NetworkStorageData {
    pub vertices: Vec<String>,
    pub edges: Vec<NetworkEdgeSeed>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct NetworkEdgeSeed {
    pub origin: String,
    pub destination: String,
    pub latency: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct ConnectionView {
    pub origin: String,
    pub destination: String,
    pub latency: f64,
    pub origin_name: String,
    pub destination_name: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct NeighborView {
    pub code: String,
    pub latency: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct VertexView {
    pub code: String,
    pub country: String,
    pub region: String,
    pub tech: String,
    pub coordinates: Option<[f64; 2]>,
    pub degree: usize,
    pub neighbors: Vec<NeighborView>,
}

#[derive(Clone, Debug, Serialize)]
pub struct TraversalView {
    pub algorithm: String,
    pub origin: String,
    pub target: Option<String>,
    pub found: bool,
    pub order: Vec<String>,
    pub order_labels: Vec<String>,
    pub path: Vec<String>,
    pub path_labels: Vec<String>,
    pub hops: Option<usize>,
    pub comparisons: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct PathDetail {
    pub code: String,
    pub country: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct SegmentView {
    pub origin: String,
    pub destination: String,
    pub latency: f64,
    pub origin_name: String,
    pub destination_name: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct RouteView {
    pub algorithm: String,
    pub found: bool,
    pub origin: String,
    pub origin_name: String,
    pub destination: String,
    pub destination_name: String,
    pub path: Vec<String>,
    pub path_details: Vec<PathDetail>,
    pub route_label: String,
    pub segments: Vec<SegmentView>,
    pub total_latency: Option<f64>,
    pub hops: Option<usize>,
    pub visited_order: Vec<String>,
    pub comparisons: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct ItineraryLatencyView {
    pub itinerary: ShortestItineraryResult,
    pub full_path_names: Vec<String>,
    pub route_label: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct IntegratedConnectivityResult {
    pub base: DestinationConsultResult,
    pub origin_code: String,
    pub hash_comparisons: usize,
    pub route: RouteView,
    pub graph_comparisons: usize,
}

/// Regras da Etapa 3: rede internacional representada por Grafo ponderado.
#[derive(Clone, Debug)]
pub struct NetworkService {
    pub graph: Graph,
}

impl NetworkService {
    pub fn new(initial_json: Option<&str>, countries: &mut CountryService) -> Result<Self, String> {
        let mut service = Self {
            graph: Graph::new(),
        };
        let raw = initial_json.unwrap_or(DEFAULT_NETWORK_JSON);
        if !raw.trim().is_empty() {
            let data: NetworkStorageData =
                serde_json::from_str(raw).map_err(|e| format!("Erro ao ler network.json: {e}"))?;
            for vertex in data.vertices {
                if !vertex.trim().is_empty() {
                    let _ = service.graph.add_vertex(&vertex);
                }
            }
            for edge in data.edges {
                if !service.graph.has_edge(&edge.origin, &edge.destination) {
                    let _ = service
                        .graph
                        .add_edge(&edge.origin, &edge.destination, edge.latency);
                }
            }
        }
        service.sync_with_countries(countries);
        service.graph.last_comparisons = 0;
        service.graph.last_algorithm = None;
        Ok(service)
    }

    pub fn sync_with_countries(&mut self, countries: &CountryService) {
        for item in countries.list_all() {
            let _ = self.graph.add_vertex(&item.code);
        }
    }

    pub fn remove_country_vertex(&mut self, code: &str) -> bool {
        self.graph.remove_vertex(code).unwrap_or(false)
    }

    fn country_label(code: &str, countries: &mut CountryService) -> String {
        let norm = code.trim().to_uppercase();
        countries
            .get_by_code(&norm)
            .map(|c| c.country)
            .unwrap_or(norm)
    }

    fn require_registered_country(
        &mut self,
        code: &str,
        countries: &mut CountryService,
    ) -> Result<String, String> {
        let norm = Graph::normalize_vertex(code)?;
        if countries.get_by_code(&norm).is_none() {
            return Err(format!(
                "O país '{}' não está cadastrado na Tabela Hash.",
                norm
            ));
        }
        let _ = self.graph.add_vertex(&norm);
        Ok(norm)
    }

    pub fn add_connection(
        &mut self,
        origin: &str,
        destination: &str,
        latency: f64,
        countries: &mut CountryService,
    ) -> Result<GraphEdge, String> {
        let u = self.require_registered_country(origin, countries)?;
        let v = self.require_registered_country(destination, countries)?;
        self.graph.add_edge(&u, &v, latency)?;
        let saved_latency = self.graph.get_edge_latency(&u, &v).unwrap_or(latency);
        Ok(GraphEdge {
            origin: u,
            destination: v,
            latency: saved_latency,
        })
    }

    pub fn update_connection(
        &mut self,
        origin: &str,
        destination: &str,
        latency: f64,
    ) -> Result<GraphEdge, String> {
        let u = Graph::normalize_vertex(origin)?;
        let v = Graph::normalize_vertex(destination)?;
        self.graph.update_edge(&u, &v, latency)?;
        let saved_latency = self.graph.get_edge_latency(&u, &v).unwrap_or(latency);
        Ok(GraphEdge {
            origin: u,
            destination: v,
            latency: saved_latency,
        })
    }

    pub fn remove_connection(&mut self, origin: &str, destination: &str) -> Result<GraphEdge, String> {
        let u = Graph::normalize_vertex(origin)?;
        let v = Graph::normalize_vertex(destination)?;
        let latency = self.graph.remove_edge(&u, &v)?;
        Ok(GraphEdge {
            origin: u,
            destination: v,
            latency,
        })
    }

    pub fn list_connections(&self, countries: &mut CountryService) -> Vec<ConnectionView> {
        self.graph
            .list_edges()
            .into_iter()
            .map(|e| ConnectionView {
                origin_name: Self::country_label(&e.origin, countries),
                destination_name: Self::country_label(&e.destination, countries),
                origin: e.origin,
                destination: e.destination,
                latency: e.latency,
            })
            .collect()
    }

    pub fn list_vertices(&mut self, countries: &mut CountryService) -> Vec<VertexView> {
        self.sync_with_countries(countries);
        let metrics = self.graph.get_metrics();
        let mut items = Vec::new();
        for code in self.graph.list_vertices() {
            let country_info = countries.get_by_code(&code);
            let neighbors = self.graph.neighbors(&code).unwrap_or_default();
            items.push(VertexView {
                code: code.clone(),
                country: country_info
                    .as_ref()
                    .map(|c| c.country.clone())
                    .unwrap_or_else(|| code.clone()),
                region: country_info
                    .as_ref()
                    .map(|c| c.region.clone())
                    .unwrap_or_else(|| "—".into()),
                tech: country_info
                    .as_ref()
                    .map(|c| c.tech.clone())
                    .unwrap_or_else(|| "—".into()),
                coordinates: country_info.map(|c| c.coordinates),
                degree: metrics.degrees.get(&code).copied().unwrap_or(0),
                neighbors: neighbors
                    .into_iter()
                    .map(|(n_code, latency)| NeighborView {
                        code: n_code,
                        latency,
                    })
                    .collect(),
            });
        }
        items
    }

    pub fn run_bfs(
        &mut self,
        origin: &str,
        target: Option<&str>,
        countries: &mut CountryService,
    ) -> Result<TraversalView, String> {
        self.sync_with_countries(countries);
        let res = self.graph.bfs(origin, target)?;
        let order_labels = res
            .order
            .iter()
            .map(|c| Self::country_label(c, countries))
            .collect();
        let path_labels = res
            .path
            .iter()
            .map(|c| Self::country_label(c, countries))
            .collect();
        Ok(TraversalView {
            algorithm: res.algorithm,
            origin: res.origin,
            target: res.target,
            found: res.found,
            order: res.order,
            order_labels,
            path: res.path,
            path_labels,
            hops: res.hops,
            comparisons: res.comparisons,
        })
    }

    pub fn run_dfs(
        &mut self,
        origin: &str,
        target: Option<&str>,
        countries: &mut CountryService,
    ) -> Result<TraversalView, String> {
        self.sync_with_countries(countries);
        let res = self.graph.dfs(origin, target)?;
        let order_labels = res
            .order
            .iter()
            .map(|c| Self::country_label(c, countries))
            .collect();
        let path_labels = res
            .path
            .iter()
            .map(|c| Self::country_label(c, countries))
            .collect();
        Ok(TraversalView {
            algorithm: res.algorithm,
            origin: res.origin,
            target: res.target,
            found: res.found,
            order: res.order,
            order_labels,
            path: res.path,
            path_labels,
            hops: res.hops,
            comparisons: res.comparisons,
        })
    }

    pub fn shortest_route(
        &mut self,
        origin: &str,
        destination: &str,
        countries: &mut CountryService,
    ) -> Result<RouteView, String> {
        self.sync_with_countries(countries);
        let res = self.graph.dijkstra(origin, destination)?;
        let origin_name = Self::country_label(&res.origin, countries);
        let destination_name = Self::country_label(&res.destination, countries);
        let path_details: Vec<PathDetail> = res
            .path
            .iter()
            .map(|c| PathDetail {
                code: c.clone(),
                country: Self::country_label(c, countries),
            })
            .collect();
        let route_label = path_details
            .iter()
            .map(|d| d.country.clone())
            .collect::<Vec<_>>()
            .join(" → ");
        let segments = res
            .segments
            .into_iter()
            .map(|seg| SegmentView {
                origin_name: Self::country_label(&seg.origin, countries),
                destination_name: Self::country_label(&seg.destination, countries),
                origin: seg.origin,
                destination: seg.destination,
                latency: seg.latency,
            })
            .collect();

        Ok(RouteView {
            algorithm: res.algorithm,
            found: res.found,
            origin: res.origin,
            origin_name,
            destination: res.destination,
            destination_name,
            path: res.path,
            path_details,
            route_label,
            segments,
            total_latency: res.total_latency,
            hops: res.hops,
            visited_order: res.visited_order,
            comparisons: res.comparisons,
        })
    }

    pub fn calculate_itinerary_latency(
        &mut self,
        stops: &[String],
        countries: &mut CountryService,
    ) -> Result<ItineraryLatencyView, String> {
        self.sync_with_countries(countries);
        let itinerary = self.graph.shortest_itinerary(stops)?;
        let full_path_names: Vec<String> = itinerary
            .full_path
            .iter()
            .map(|c| Self::country_label(c, countries))
            .collect();
        let route_label = full_path_names.join(" → ");
        Ok(ItineraryLatencyView {
            itinerary,
            full_path_names,
            route_label,
        })
    }

    pub fn consult_integrated_connectivity(
        &mut self,
        client_id: u64,
        origin_code: &str,
        destination_code: &str,
        clients: &mut ClientService,
        countries: &mut CountryService,
    ) -> Result<IntegratedConnectivityResult, String> {
        let clean_origin = Graph::normalize_vertex(origin_code)?;
        let clean_dest = Graph::normalize_vertex(destination_code)?;

        let client_dest_check = clients.consult_destination(client_id, &clean_dest, countries)?;
        let origin_country = countries.get_by_code(&clean_origin).ok_or_else(|| {
            format!(
                "O país de origem '{}' não foi encontrado na Tabela Hash.",
                clean_origin
            )
        })?;
        let origin_hash_comparisons = countries.get_instrumentation().last_search_comparisons;

        self.sync_with_countries(countries);
        let route = if client_dest_check.country.is_some() && self.graph.has_vertex(&clean_dest) {
            self.shortest_route(&clean_origin, &clean_dest, countries)?
        } else {
            RouteView {
                algorithm: "Dijkstra".into(),
                found: false,
                origin: clean_origin.clone(),
                origin_name: origin_country.country.clone(),
                destination: clean_dest.clone(),
                destination_name: clean_dest.clone(),
                path: Vec::new(),
                path_details: Vec::new(),
                route_label: String::new(),
                segments: Vec::new(),
                total_latency: None,
                hops: None,
                visited_order: Vec::new(),
                comparisons: 0,
            }
        };

        let hash_comparisons = client_dest_check.hash_comparisons + origin_hash_comparisons;
        let graph_comparisons = route.comparisons;

        Ok(IntegratedConnectivityResult {
            base: client_dest_check,
            origin_code: clean_origin,
            hash_comparisons,
            route,
            graph_comparisons,
        })
    }

    pub fn get_instrumentation(&mut self, countries: &CountryService) -> GraphMetrics {
        self.sync_with_countries(countries);
        self.graph.get_metrics()
    }

    pub fn to_json(&self) -> String {
        let data = NetworkStorageData {
            vertices: self.graph.list_vertices(),
            edges: self
                .graph
                .list_edges()
                .into_iter()
                .map(|e| NetworkEdgeSeed {
                    origin: e.origin,
                    destination: e.destination,
                    latency: e.latency,
                })
                .collect(),
        };
        serde_json::to_string(&data).unwrap_or_else(|_| "{}".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_integrated_three_structures() {
        let mut countries = CountryService::new(None, 11).unwrap();
        let mut clients = ClientService::new(Some("[]")).unwrap();
        clients
            .create(
                58372,
                "Maria Silva",
                "maria@example.com",
                "ESIM-83921",
                102,
                "ativo",
            )
            .unwrap();
        let mut network = NetworkService::new(None, &mut countries).unwrap();

        let res = network
            .consult_integrated_connectivity(58372, "br", "it", &mut clients, &mut countries)
            .unwrap();
        assert!(res.base.can_connect);
        assert!(res.route.found);
        assert_eq!(res.route.route_label, "Brasil → Portugal → França → Itália");
        assert_eq!(res.route.total_latency, Some(185.0));
        assert!(res.base.tree_comparisons > 0);
        assert!(res.hash_comparisons > 0);
        assert!(res.graph_comparisons > 0);
    }
}
