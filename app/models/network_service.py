"""Regras da Etapa 3: rede internacional representada por Grafo ponderado."""
from typing import Any

from app.models.graph import Graph
from app.repository.network_repository import NetworkRepository


class NetworkModel:
    """
    Gerencia a topologia da rede GlobalSIM em memória através do Grafo ponderado,
    mantendo persistência em JSON e integração com Tabela Hash (países) e Árvore B (clientes).
    """

    def __init__(
        self,
        repository: NetworkRepository | None = None,
        countries: Any = None,
    ) -> None:
        self.repository = repository if repository is not None else NetworkRepository()
        self.countries = countries
        self.graph = Graph()
        self._load_initial_data()

    def _load_initial_data(self) -> None:
        data = self.repository.load()
        for vertex in data.get("vertices", []):
            if isinstance(vertex, str) and vertex.strip():
                self.graph.add_vertex(vertex)

        for edge in data.get("edges", []):
            if not isinstance(edge, dict):
                continue
            origin = edge.get("origin", "")
            destination = edge.get("destination", "")
            latency = edge.get("latency")
            if origin and destination and latency is not None:
                if not self.graph.has_edge(origin, destination):
                    self.graph.add_edge(origin, destination, latency)

        self.sync_with_countries()
        self.graph.last_comparisons = 0
        self.graph.last_algorithm = None

    def sync_with_countries(self) -> None:
        """Garante que todos os países da Tabela Hash existam como vértices no Grafo."""
        if self.countries is None:
            return
        for item in self.countries.list_all():
            self.graph.add_vertex(item["code"])

    def remove_country_vertex(self, code: str) -> bool:
        """Remove o vértice de um país removido da Tabela Hash e persiste."""
        removed = self.graph.remove_vertex(code)
        if removed:
            self._persist()
        return removed

    def _persist(self) -> None:
        self.repository.save(
            {
                "vertices": self.graph.list_vertices(),
                "edges": self.graph.list_edges(),
            }
        )

    def _country_label(self, code: str) -> str:
        norm = code.strip().upper()
        if self.countries is not None:
            found = self.countries.get_by_code(norm)
            if found:
                return found["country"]
        return norm

    def _require_registered_country(self, code: str) -> str:
        norm = self.graph._normalize_vertex(code)
        if self.countries is not None:
            if self.countries.get_by_code(norm) is None:
                raise KeyError(f"O país '{norm}' não está cadastrado na Tabela Hash.")
            self.graph.add_vertex(norm)
        elif not self.graph.has_vertex(norm):
            raise KeyError(f"O país '{norm}' não existe no grafo da rede.")
        return norm

    def add_connection(
        self, origin: str, destination: str, latency: int | float
    ) -> dict[str, Any]:
        u = self._require_registered_country(origin)
        v = self._require_registered_country(destination)
        self.graph.add_edge(u, v, latency)
        try:
            self._persist()
        except OSError:
            self.graph.remove_edge(u, v)
            raise
        return {
            "origin": u,
            "destination": v,
            "latency": self.graph.get_edge_latency(u, v),
        }

    def update_connection(
        self, origin: str, destination: str, latency: int | float
    ) -> dict[str, Any]:
        u = self.graph._normalize_vertex(origin)
        v = self.graph._normalize_vertex(destination)
        previous_latency = self.graph.get_edge_latency(u, v)
        self.graph.update_edge(u, v, latency)
        try:
            self._persist()
        except OSError:
            if previous_latency is not None:
                self.graph.update_edge(u, v, previous_latency)
            raise
        return {
            "origin": u,
            "destination": v,
            "latency": self.graph.get_edge_latency(u, v),
        }

    def remove_connection(self, origin: str, destination: str) -> dict[str, Any]:
        u = self.graph._normalize_vertex(origin)
        v = self.graph._normalize_vertex(destination)
        removed_latency = self.graph.remove_edge(u, v)
        try:
            self._persist()
        except OSError:
            self.graph.add_edge(u, v, removed_latency)
            raise
        return {"origin": u, "destination": v, "latency": removed_latency}

    def list_connections(self) -> list[dict[str, Any]]:
        edges = self.graph.list_edges()
        return [
            {
                **edge,
                "origin_name": self._country_label(edge["origin"]),
                "destination_name": self._country_label(edge["destination"]),
            }
            for edge in edges
        ]

    def list_vertices(self) -> list[dict[str, Any]]:
        self.sync_with_countries()
        metrics = self.graph.get_metrics()
        items: list[dict[str, Any]] = []
        for code in self.graph.list_vertices():
            country_info = (
                self.countries.get_by_code(code) if self.countries is not None else None
            )
            neighbors = self.graph.neighbors(code)
            items.append(
                {
                    "code": code,
                    "country": country_info["country"] if country_info else code,
                    "region": country_info["region"] if country_info else "—",
                    "tech": country_info["tech"] if country_info else "—",
                    "coordinates": country_info["coordinates"] if country_info else None,
                    "degree": metrics["degrees"].get(code, 0),
                    "neighbors": [
                        {"code": n_code, "latency": w} for n_code, w in neighbors
                    ],
                }
            )
        return items

    def run_bfs(self, origin: str, target: str | None = None) -> dict[str, Any]:
        self.sync_with_countries()
        result = self.graph.bfs(origin, target or None)
        result["order_labels"] = [self._country_label(c) for c in result["order"]]
        result["path_labels"] = [self._country_label(c) for c in result["path"]]
        return result

    def run_dfs(self, origin: str, target: str | None = None) -> dict[str, Any]:
        self.sync_with_countries()
        result = self.graph.dfs(origin, target or None)
        result["order_labels"] = [self._country_label(c) for c in result["order"]]
        result["path_labels"] = [self._country_label(c) for c in result["path"]]
        return result

    def shortest_route(self, origin: str, destination: str) -> dict[str, Any]:
        self.sync_with_countries()
        result = self.graph.dijkstra(origin, destination)
        result["origin_name"] = self._country_label(result["origin"])
        result["destination_name"] = self._country_label(result["destination"])
        result["path_details"] = [
            {"code": code, "country": self._country_label(code)}
            for code in result["path"]
        ]
        result["route_label"] = " → ".join(
            item["country"] for item in result["path_details"]
        )
        result["segments"] = [
            {
                **seg,
                "origin_name": self._country_label(seg["origin"]),
                "destination_name": self._country_label(seg["destination"]),
            }
            for seg in result["segments"]
        ]
        return result

    def calculate_itinerary_latency(self, stops: list[str]) -> dict[str, Any]:
        """Integra o roteiro multi-destinos (diferencial) ao Grafo via Dijkstra."""
        self.sync_with_countries()
        itinerary = self.graph.shortest_itinerary(stops)
        itinerary["full_path_names"] = [
            self._country_label(code) for code in itinerary["full_path"]
        ]
        itinerary["route_label"] = " → ".join(itinerary["full_path_names"])
        for leg in itinerary["legs"]:
            leg["origin_name"] = self._country_label(leg["origin"])
            leg["destination_name"] = self._country_label(leg["destination"])
            leg["path_names"] = [self._country_label(c) for c in leg.get("path", [])]
        return itinerary

    def consult_integrated_connectivity(
        self,
        client_id: Any,
        origin_code: str,
        destination_code: str,
        clients: Any,
        countries: Any,
    ) -> dict[str, Any]:
        """
        Consulta final integrada (Etapa 3):
        1. Árvore B -> busca cliente pelo ID
        2. Tabela Hash -> verifica cobertura do destino e da origem
        3. Pacote -> verifica compatibilidade e status do cliente
        4. Grafo (Dijkstra) -> calcula rota de menor latência entre origem e destino
        """
        clean_origin = self.graph._normalize_vertex(origin_code)
        clean_dest = self.graph._normalize_vertex(destination_code)

        # Passos 1, 2 e 3: Árvore B + Tabela Hash + Pacote
        client_dest_check = clients.consult_destination(client_id, clean_dest, countries)
        origin_country = countries.get_by_code(clean_origin)
        origin_hash_comparisons = countries.get_instrumentation()["last_search_comparisons"]

        if origin_country is None:
            raise KeyError(
                f"O país de origem '{clean_origin}' não foi encontrado na Tabela Hash."
            )

        # Passo 4 e 5: Grafo + Dijkstra
        self.sync_with_countries()
        if client_dest_check["country"] is not None and self.graph.has_vertex(clean_dest):
            route = self.shortest_route(clean_origin, clean_dest)
        else:
            route = {
                "algorithm": "Dijkstra",
                "found": False,
                "origin": clean_origin,
                "origin_name": origin_country["country"],
                "destination": clean_dest,
                "destination_name": clean_dest,
                "path": [],
                "path_details": [],
                "route_label": "",
                "segments": [],
                "total_latency": None,
                "hops": None,
                "visited_order": [],
                "comparisons": 0,
            }

        return {
            **client_dest_check,
            "origin_code": clean_origin,
            "origin_country": origin_country,
            "hash_comparisons": client_dest_check["hash_comparisons"] + origin_hash_comparisons,
            "route": route,
            "graph_comparisons": route["comparisons"],
        }

    def get_instrumentation(self) -> dict[str, Any]:
        self.sync_with_countries()
        return self.graph.get_metrics()

    def get_graph_payload(self) -> dict[str, Any]:
        """Dados prontos para serialização na visualização interativa do Grafo."""
        vertices = self.list_vertices()
        edges = self.list_connections()
        metrics = self.graph.get_metrics()
        return {
            "nodes": [
                {
                    "code": v["code"],
                    "country": v["country"],
                    "region": v["region"],
                    "degree": v["degree"],
                }
                for v in vertices
            ],
            "edges": edges,
            "metrics": metrics,
        }
