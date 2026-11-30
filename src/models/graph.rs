use serde::Serialize;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GraphEdge {
    pub origin: String,
    pub destination: String,
    pub latency: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct TraversalResult {
    pub algorithm: String,
    pub origin: String,
    pub target: Option<String>,
    pub found: bool,
    pub order: Vec<String>,
    pub levels: BTreeMap<String, usize>,
    pub edges: Vec<GraphEdge>,
    pub path: Vec<String>,
    pub hops: Option<usize>,
    pub comparisons: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct DijkstraResult {
    pub algorithm: String,
    pub found: bool,
    pub origin: String,
    pub destination: String,
    pub path: Vec<String>,
    pub segments: Vec<GraphEdge>,
    pub total_latency: Option<f64>,
    pub hops: Option<usize>,
    pub visited_order: Vec<String>,
    pub comparisons: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct DisconnectedLeg {
    pub origin: String,
    pub destination: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ShortestItineraryResult {
    pub valid: bool,
    pub complete: bool,
    pub stops: Vec<String>,
    pub legs: Vec<DijkstraResult>,
    pub full_path: Vec<String>,
    pub total_latency: Option<f64>,
    pub total_hops: usize,
    pub total_comparisons: usize,
    pub disconnected_legs: Vec<DisconnectedLeg>,
}

#[derive(Clone, Debug, Serialize)]
pub struct GraphMetrics {
    pub total_vertices: usize,
    pub total_edges: usize,
    pub is_connected: bool,
    pub components_count: usize,
    pub components: Vec<Vec<String>>,
    pub avg_degree: f64,
    pub density: f64,
    pub degrees: BTreeMap<String, usize>,
    pub hub_vertices: Vec<String>,
    pub max_degree: usize,
    pub last_algorithm: Option<String>,
    pub last_comparisons: usize,
}

#[derive(Clone, Debug)]
struct HeapItem {
    dist: f64,
    vertex: String,
}

impl PartialEq for HeapItem {
    fn eq(&self, other: &Self) -> bool {
        self.dist == other.dist && self.vertex == other.vertex
    }
}

impl Eq for HeapItem {}

impl Ord for HeapItem {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .dist
            .partial_cmp(&self.dist)
            .unwrap_or(Ordering::Equal)
            .then_with(|| other.vertex.cmp(&self.vertex))
    }
}

impl PartialOrd for HeapItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Grafo ponderado não direcionado representado por lista de adjacência.
/// Cada vértice representa um país (código ISO) e cada aresta representa
/// uma conexão internacional com latência simulada em milissegundos.
#[derive(Clone, Debug, Default)]
pub struct Graph {
    pub adjacency: BTreeMap<String, BTreeMap<String, f64>>,
    pub last_comparisons: usize,
    pub last_algorithm: Option<String>,
}

impl Graph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn normalize_vertex(code: &str) -> Result<String, String> {
        let trimmed = code.trim();
        if trimmed.is_empty() {
            return Err("O código do país (vértice) deve ser uma string não vazia.".into());
        }
        Ok(trimmed.to_uppercase())
    }

    pub fn normalize_latency(latency: f64) -> Result<f64, String> {
        if !latency.is_finite() || latency <= 0.0 {
            return Err("A latência da conexão deve ser maior que zero (em ms).".into());
        }
        Ok((latency * 100.0).round() / 100.0)
    }

    pub fn add_vertex(&mut self, code: &str) -> Result<bool, String> {
        let vertex = Self::normalize_vertex(code)?;
        if self.adjacency.contains_key(&vertex) {
            return Ok(false);
        }
        self.adjacency.insert(vertex, BTreeMap::new());
        Ok(true)
    }

    pub fn remove_vertex(&mut self, code: &str) -> Result<bool, String> {
        let vertex = Self::normalize_vertex(code)?;
        if !self.adjacency.contains_key(&vertex) {
            return Ok(false);
        }
        let neighbors: Vec<String> = self.adjacency[&vertex].keys().cloned().collect();
        for nb in neighbors {
            if let Some(map) = self.adjacency.get_mut(&nb) {
                map.remove(&vertex);
            }
        }
        self.adjacency.remove(&vertex);
        Ok(true)
    }

    pub fn has_vertex(&self, code: &str) -> bool {
        Self::normalize_vertex(code)
            .map(|v| self.adjacency.contains_key(&v))
            .unwrap_or(false)
    }

    pub fn list_vertices(&self) -> Vec<String> {
        self.adjacency.keys().cloned().collect()
    }

    fn require_vertex(&self, code: &str) -> Result<String, String> {
        let vertex = Self::normalize_vertex(code)?;
        if !self.adjacency.contains_key(&vertex) {
            return Err(format!("O país '{}' não existe no grafo da rede.", vertex));
        }
        Ok(vertex)
    }

    pub fn neighbors(&self, code: &str) -> Result<Vec<(String, f64)>, String> {
        let vertex = self.require_vertex(code)?;
        Ok(self.adjacency[&vertex]
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect())
    }

    pub fn add_edge(&mut self, origin: &str, destination: &str, latency: f64) -> Result<(), String> {
        let u = Self::normalize_vertex(origin)?;
        let v = Self::normalize_vertex(destination)?;
        if u == v {
            return Err("Origem e destino da conexão devem ser países diferentes.".into());
        }
        let weight = Self::normalize_latency(latency)?;

        self.adjacency.entry(u.clone()).or_default();
        self.adjacency.entry(v.clone()).or_default();

        if self.adjacency[&u].contains_key(&v) {
            return Err(format!("Já existe conexão entre '{}' e '{}'.", u, v));
        }

        self.adjacency.get_mut(&u).unwrap().insert(v.clone(), weight);
        self.adjacency.get_mut(&v).unwrap().insert(u, weight);
        Ok(())
    }

    pub fn update_edge(&mut self, origin: &str, destination: &str, latency: f64) -> Result<(), String> {
        let u = self.require_vertex(origin)?;
        let v = self.require_vertex(destination)?;
        if !self.adjacency[&u].contains_key(&v) {
            return Err(format!("Conexão entre '{}' e '{}' não encontrada.", u, v));
        }
        let weight = Self::normalize_latency(latency)?;
        self.adjacency.get_mut(&u).unwrap().insert(v.clone(), weight);
        self.adjacency.get_mut(&v).unwrap().insert(u, weight);
        Ok(())
    }

    pub fn remove_edge(&mut self, origin: &str, destination: &str) -> Result<f64, String> {
        let u = self.require_vertex(origin)?;
        let v = self.require_vertex(destination)?;
        let Some(weight) = self.adjacency.get_mut(&u).and_then(|m| m.remove(&v)) else {
            return Err(format!("Conexão entre '{}' e '{}' não encontrada.", u, v));
        };
        if let Some(m) = self.adjacency.get_mut(&v) {
            m.remove(&u);
        }
        Ok(weight)
    }

    pub fn has_edge(&self, origin: &str, destination: &str) -> bool {
        let (Ok(u), Ok(v)) = (Self::normalize_vertex(origin), Self::normalize_vertex(destination)) else {
            return false;
        };
        self.adjacency
            .get(&u)
            .map(|m| m.contains_key(&v))
            .unwrap_or(false)
    }

    pub fn get_edge_latency(&self, origin: &str, destination: &str) -> Option<f64> {
        let u = Self::normalize_vertex(origin).ok()?;
        let v = Self::normalize_vertex(destination).ok()?;
        self.adjacency.get(&u).and_then(|m| m.get(&v).copied())
    }

    pub fn list_edges(&self) -> Vec<GraphEdge> {
        let mut edges = Vec::new();
        for (u, neighbors) in &self.adjacency {
            for (v, latency) in neighbors {
                if u < v {
                    edges.push(GraphEdge {
                        origin: u.clone(),
                        destination: v.clone(),
                        latency: *latency,
                    });
                }
            }
        }
        edges
    }

    fn reconstruct_path(parent: &BTreeMap<String, Option<String>>, target: &str) -> Vec<String> {
        let mut path = Vec::new();
        let mut curr = Some(target.to_string());
        while let Some(node) = curr {
            path.push(node.clone());
            curr = parent.get(&node).cloned().flatten();
        }
        path.reverse();
        path
    }

    pub fn bfs(&mut self, start: &str, target: Option<&str>) -> Result<TraversalResult, String> {
        let origin = self.require_vertex(start)?;
        let goal = match target {
            Some(t) if !t.trim().is_empty() => Some(self.require_vertex(t)?),
            _ => None,
        };

        let mut visited: BTreeSet<String> = BTreeSet::new();
        visited.insert(origin.clone());
        let mut parent: BTreeMap<String, Option<String>> = BTreeMap::new();
        parent.insert(origin.clone(), None);
        let mut levels: BTreeMap<String, usize> = BTreeMap::new();
        levels.insert(origin.clone(), 0);
        let mut order = Vec::new();
        let mut edges = Vec::new();
        let mut queue = VecDeque::new();
        queue.push_back(origin.clone());
        let mut comparisons = 0;
        let mut found = match &goal {
            Some(g) => g == &origin,
            None => true,
        };

        while let Some(current) = queue.pop_front() {
            order.push(current.clone());
            if let Some(g) = &goal {
                if &current == g {
                    found = true;
                    break;
                }
            }

            let neighbors: Vec<(String, f64)> = self.adjacency[&current]
                .iter()
                .map(|(k, v)| (k.clone(), *v))
                .collect();
            for (neighbor, weight) in neighbors {
                comparisons += 1;
                if !visited.contains(&neighbor) {
                    visited.insert(neighbor.clone());
                    parent.insert(neighbor.clone(), Some(current.clone()));
                    levels.insert(neighbor.clone(), levels[&current] + 1);
                    edges.push(GraphEdge {
                        origin: current.clone(),
                        destination: neighbor.clone(),
                        latency: weight,
                    });
                    queue.push_back(neighbor.clone());
                    if let Some(g) = &goal {
                        if &neighbor == g {
                            found = true;
                            order.push(neighbor);
                            queue.clear();
                            break;
                        }
                    }
                }
            }
        }

        let path = match (&goal, found) {
            (Some(g), true) => Self::reconstruct_path(&parent, g),
            _ => Vec::new(),
        };
        let hops = if path.is_empty() {
            None
        } else {
            Some(path.len().saturating_sub(1))
        };

        self.last_comparisons = comparisons;
        self.last_algorithm = Some("BFS".into());

        Ok(TraversalResult {
            algorithm: "BFS".into(),
            origin,
            target: goal,
            found,
            order,
            levels,
            edges,
            path,
            hops,
            comparisons,
        })
    }

    pub fn dfs(&mut self, start: &str, target: Option<&str>) -> Result<TraversalResult, String> {
        let origin = self.require_vertex(start)?;
        let goal = match target {
            Some(t) if !t.trim().is_empty() => Some(self.require_vertex(t)?),
            _ => None,
        };

        let mut visited = BTreeSet::new();
        let mut parent = BTreeMap::new();
        parent.insert(origin.clone(), None);
        let mut order = Vec::new();
        let mut edges = Vec::new();
        let mut comparisons = 0;
        let mut found = false;

        self.dfs_visit(
            &origin,
            goal.as_deref(),
            &mut visited,
            &mut parent,
            &mut order,
            &mut edges,
            &mut comparisons,
            &mut found,
        );

        if goal.is_none() {
            found = true;
        }

        let path = match (&goal, found) {
            (Some(g), true) => Self::reconstruct_path(&parent, g),
            _ => Vec::new(),
        };
        let hops = if path.is_empty() {
            None
        } else {
            Some(path.len().saturating_sub(1))
        };

        self.last_comparisons = comparisons;
        self.last_algorithm = Some("DFS".into());

        Ok(TraversalResult {
            algorithm: "DFS".into(),
            origin,
            target: goal,
            found,
            order,
            levels: BTreeMap::new(),
            edges,
            path,
            hops,
            comparisons,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn dfs_visit(
        &self,
        node: &str,
        goal: Option<&str>,
        visited: &mut BTreeSet<String>,
        parent: &mut BTreeMap<String, Option<String>>,
        order: &mut Vec<String>,
        edges: &mut Vec<GraphEdge>,
        comparisons: &mut usize,
        found: &mut bool,
    ) -> bool {
        visited.insert(node.to_string());
        order.push(node.to_string());
        if let Some(g) = goal {
            if node == g {
                *found = true;
                return true;
            }
        }

        if let Some(neighbors) = self.adjacency.get(node) {
            for (neighbor, weight) in neighbors {
                *comparisons += 1;
                if !visited.contains(neighbor) {
                    parent.insert(neighbor.clone(), Some(node.to_string()));
                    edges.push(GraphEdge {
                        origin: node.to_string(),
                        destination: neighbor.clone(),
                        latency: *weight,
                    });
                    if self.dfs_visit(
                        neighbor,
                        goal,
                        visited,
                        parent,
                        order,
                        edges,
                        comparisons,
                        found,
                    ) {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn dijkstra(&mut self, origin: &str, destination: &str) -> Result<DijkstraResult, String> {
        let start = self.require_vertex(origin)?;
        let goal = self.require_vertex(destination)?;

        if start == goal {
            self.last_comparisons = 0;
            self.last_algorithm = Some("Dijkstra".into());
            return Ok(DijkstraResult {
                algorithm: "Dijkstra".into(),
                found: true,
                origin: start.clone(),
                destination: goal,
                path: vec![start.clone()],
                segments: Vec::new(),
                total_latency: Some(0.0),
                hops: Some(0),
                visited_order: vec![start],
                comparisons: 0,
            });
        }

        let mut distances: BTreeMap<String, f64> = self
            .adjacency
            .keys()
            .map(|v| (v.clone(), f64::INFINITY))
            .collect();
        distances.insert(start.clone(), 0.0);

        let mut previous: BTreeMap<String, Option<String>> = BTreeMap::new();
        previous.insert(start.clone(), None);
        let mut visited = BTreeSet::new();
        let mut visited_order = Vec::new();
        let mut heap = BinaryHeap::new();
        heap.push(HeapItem {
            dist: 0.0,
            vertex: start.clone(),
        });
        let mut comparisons = 0;

        while let Some(HeapItem {
            dist: current_dist,
            vertex: current,
        }) = heap.pop()
        {
            if visited.contains(&current) {
                continue;
            }
            visited.insert(current.clone());
            visited_order.push(current.clone());

            if current == goal {
                break;
            }

            if current_dist > distances[&current] {
                continue;
            }

            for (neighbor, weight) in &self.adjacency[&current] {
                comparisons += 1;
                if visited.contains(neighbor) {
                    continue;
                }
                let candidate = current_dist + *weight;
                if candidate < distances[neighbor] {
                    distances.insert(neighbor.clone(), candidate);
                    previous.insert(neighbor.clone(), Some(current.clone()));
                    heap.push(HeapItem {
                        dist: candidate,
                        vertex: neighbor.clone(),
                    });
                }
            }
        }

        self.last_comparisons = comparisons;
        self.last_algorithm = Some("Dijkstra".into());

        if !distances[&goal].is_finite() {
            return Ok(DijkstraResult {
                algorithm: "Dijkstra".into(),
                found: false,
                origin: start,
                destination: goal,
                path: Vec::new(),
                segments: Vec::new(),
                total_latency: None,
                hops: None,
                visited_order,
                comparisons,
            });
        }

        let path = Self::reconstruct_path(&previous, &goal);
        let mut segments = Vec::new();
        for idx in 0..path.len().saturating_sub(1) {
            let u = &path[idx];
            let v = &path[idx + 1];
            segments.push(GraphEdge {
                origin: u.clone(),
                destination: v.clone(),
                latency: self.adjacency[u][v],
            });
        }

        let total_latency = (distances[&goal] * 100.0).round() / 100.0;

        Ok(DijkstraResult {
            algorithm: "Dijkstra".into(),
            found: true,
            origin: start,
            destination: goal,
            path,
            hops: Some(segments.len()),
            segments,
            total_latency: Some(total_latency),
            visited_order,
            comparisons,
        })
    }

    pub fn shortest_itinerary(&mut self, stops: &[String]) -> Result<ShortestItineraryResult, String> {
        let mut normalized = Vec::new();
        for code in stops {
            if !code.trim().is_empty() {
                normalized.push(Self::normalize_vertex(code)?);
            }
        }

        if normalized.len() < 2 {
            return Ok(ShortestItineraryResult {
                valid: false,
                complete: false,
                total_latency: if normalized.len() == 1 { Some(0.0) } else { None },
                stops: normalized,
                legs: Vec::new(),
                full_path: Vec::new(),
                total_hops: 0,
                total_comparisons: 0,
                disconnected_legs: Vec::new(),
            });
        }

        let mut legs = Vec::new();
        let mut disconnected = Vec::new();
        let mut full_path = vec![normalized[0].clone()];
        let mut total_latency = 0.0;
        let mut total_hops = 0;
        let mut total_comparisons = 0;
        let mut complete = true;

        for idx in 0..normalized.len() - 1 {
            let u = &normalized[idx];
            let v = &normalized[idx + 1];

            if !self.has_vertex(u) || !self.has_vertex(v) {
                complete = false;
                disconnected.push(DisconnectedLeg {
                    origin: u.clone(),
                    destination: v.clone(),
                });
                legs.push(DijkstraResult {
                    algorithm: "Dijkstra".into(),
                    found: false,
                    origin: u.clone(),
                    destination: v.clone(),
                    path: Vec::new(),
                    segments: Vec::new(),
                    total_latency: None,
                    hops: None,
                    visited_order: Vec::new(),
                    comparisons: 0,
                });
                continue;
            }

            let result = self.dijkstra(u, v)?;
            total_comparisons += result.comparisons;
            if !result.found {
                complete = false;
                disconnected.push(DisconnectedLeg {
                    origin: u.clone(),
                    destination: v.clone(),
                });
            } else {
                total_latency += result.total_latency.unwrap_or(0.0);
                total_hops += result.hops.unwrap_or(0);
                full_path.extend(result.path.iter().skip(1).cloned());
            }
            legs.push(result);
        }

        Ok(ShortestItineraryResult {
            valid: true,
            complete,
            stops: normalized,
            legs,
            full_path,
            total_latency: if complete {
                Some((total_latency * 100.0).round() / 100.0)
            } else {
                None
            },
            total_hops,
            total_comparisons,
            disconnected_legs: disconnected,
        })
    }

    pub fn connected_components(&mut self) -> Vec<Vec<String>> {
        let mut remaining: BTreeSet<String> = self.adjacency.keys().cloned().collect();
        let mut components = Vec::new();
        let saved_comparisons = self.last_comparisons;
        let saved_algo = self.last_algorithm.clone();

        while let Some(seed) = remaining.iter().next().cloned() {
            if let Ok(traversal) = self.bfs(&seed, None) {
                let mut component = traversal.order;
                component.sort();
                for v in &component {
                    remaining.remove(v);
                }
                components.push(component);
            } else {
                remaining.remove(&seed);
            }
        }

        self.last_comparisons = saved_comparisons;
        self.last_algorithm = saved_algo;
        components
    }

    pub fn get_metrics(&mut self) -> GraphMetrics {
        let vertices = self.list_vertices();
        let edges = self.list_edges();
        let num_v = vertices.len();
        let num_e = edges.len();

        let degrees: BTreeMap<String, usize> = vertices
            .iter()
            .map(|v| (v.clone(), self.adjacency[v].len()))
            .collect();
        let max_degree = degrees.values().copied().max().unwrap_or(0);
        let hub_vertices = degrees
            .iter()
            .filter(|(_, deg)| **deg == max_degree && **deg > 0)
            .map(|(v, _)| v.clone())
            .collect();

        let avg_degree = if num_v > 0 {
            (((2 * num_e) as f64 / num_v as f64) * 100.0).round() / 100.0
        } else {
            0.0
        };
        let max_possible_edges = (num_v * num_v.saturating_sub(1)) as f64 / 2.0;
        let density = if max_possible_edges > 0.0 {
            ((num_e as f64 / max_possible_edges) * 100.0).round() / 100.0
        } else {
            0.0
        };

        let components = if num_v > 0 {
            self.connected_components()
        } else {
            Vec::new()
        };

        GraphMetrics {
            total_vertices: num_v,
            total_edges: num_e,
            is_connected: num_v > 0 && components.len() == 1,
            components_count: components.len(),
            components,
            avg_degree,
            density,
            degrees,
            hub_vertices,
            max_degree,
            last_algorithm: self.last_algorithm.clone(),
            last_comparisons: self.last_comparisons,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_default_graph() -> Graph {
        let mut g = Graph::new();
        for code in ["BR", "CA", "ES", "FR", "IT", "JP", "PT", "US"] {
            g.add_vertex(code).unwrap();
        }
        for (u, v, w) in [
            ("BR", "US", 80.0),
            ("BR", "PT", 120.0),
            ("US", "CA", 20.0),
            ("PT", "ES", 30.0),
            ("PT", "FR", 40.0),
            ("CA", "JP", 110.0),
            ("FR", "IT", 25.0),
        ] {
            g.add_edge(u, v, w).unwrap();
        }
        g
    }

    #[test]
    fn test_graph_metrics_and_validations() {
        let mut g = build_default_graph();
        let m = g.get_metrics();
        assert_eq!(m.total_vertices, 8);
        assert_eq!(m.total_edges, 7);
        assert!(m.is_connected);
        assert_eq!(m.hub_vertices, vec!["PT".to_string()]);
        assert_eq!(m.max_degree, 3);

        assert!(g.add_edge("BR", "BR", 10.0).is_err());
        assert!(g.add_edge("BR", "US", 50.0).is_err());
        assert!(g.add_edge("BR", "IT", 0.0).is_err());
    }

    #[test]
    fn test_graph_bfs_dfs_and_dijkstra() {
        let mut g = build_default_graph();

        let bfs = g.bfs("br", None).unwrap();
        assert_eq!(
            bfs.order,
            vec!["BR", "PT", "US", "ES", "FR", "CA", "IT", "JP"]
        );

        let bfs_it = g.bfs("BR", Some("IT")).unwrap();
        assert!(bfs_it.found);
        assert_eq!(bfs_it.path, vec!["BR", "PT", "FR", "IT"]);

        let dfs = g.dfs("BR", None).unwrap();
        assert_eq!(
            dfs.order,
            vec!["BR", "PT", "ES", "FR", "IT", "US", "CA", "JP"]
        );

        let d = g.dijkstra("BR", "IT").unwrap();
        assert!(d.found);
        assert_eq!(d.path, vec!["BR", "PT", "FR", "IT"]);
        assert_eq!(d.total_latency, Some(185.0));

        let itin = g
            .shortest_itinerary(&["PT".into(), "ES".into(), "FR".into(), "IT".into()])
            .unwrap();
        assert!(itin.complete);
        assert_eq!(itin.total_latency, Some(125.0));
        assert_eq!(itin.full_path, vec!["PT", "ES", "PT", "FR", "IT"]);
    }
}
