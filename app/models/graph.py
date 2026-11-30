from collections import deque
import heapq
import math
from typing import Any


class Graph:
    """
    Grafo ponderado não direcionado representado por lista de adjacência.
    Cada vértice representa um país (código ISO) e cada aresta representa
    uma conexão internacional com latência simulada em milissegundos.
    """

    def __init__(self) -> None:
        self.adjacency: dict[str, dict[str, int | float]] = {}
        self.last_comparisons: int = 0
        self.last_algorithm: str | None = None

    @staticmethod
    def _normalize_vertex(code: str) -> str:
        if not isinstance(code, str) or not code.strip():
            raise ValueError("O código do país (vértice) deve ser uma string não vazia.")
        return code.strip().upper()

    @staticmethod
    def _normalize_latency(latency: Any) -> int | float:
        if isinstance(latency, bool):
            raise ValueError("A latência da conexão deve ser um número positivo.")
        try:
            value = float(latency)
        except (TypeError, ValueError):
            raise ValueError("A latência da conexão deve ser um número válido.") from None
        if not math.isfinite(value) or value <= 0:
            raise ValueError("A latência da conexão deve ser maior que zero (em ms).")
        return int(value) if value.is_integer() else round(value, 2)

    def add_vertex(self, code: str) -> bool:
        """Adiciona um vértice ao grafo. Retorna True se foi criado agora."""
        vertex = self._normalize_vertex(code)
        if vertex in self.adjacency:
            return False
        self.adjacency[vertex] = {}
        return True

    def remove_vertex(self, code: str) -> bool:
        """Remove um vértice e todas as arestas ligadas a ele."""
        vertex = self._normalize_vertex(code)
        if vertex not in self.adjacency:
            return False
        for neighbor in list(self.adjacency[vertex].keys()):
            self.adjacency[neighbor].pop(vertex, None)
        del self.adjacency[vertex]
        return True

    def has_vertex(self, code: str) -> bool:
        if not isinstance(code, str) or not code.strip():
            return False
        return self._normalize_vertex(code) in self.adjacency

    def list_vertices(self) -> list[str]:
        return sorted(self.adjacency.keys())

    def neighbors(self, code: str) -> list[tuple[str, int | float]]:
        vertex = self._require_vertex(code)
        return sorted(self.adjacency[vertex].items(), key=lambda item: item[0])

    def _require_vertex(self, code: str) -> str:
        vertex = self._normalize_vertex(code)
        if vertex not in self.adjacency:
            raise KeyError(f"O país '{vertex}' não existe no grafo da rede.")
        return vertex

    def add_edge(self, origin: str, destination: str, latency: int | float) -> None:
        """Adiciona uma aresta não direcionada ponderada entre dois países."""
        u = self._normalize_vertex(origin)
        v = self._normalize_vertex(destination)
        if u == v:
            raise ValueError("Origem e destino da conexão devem ser países diferentes.")
        weight = self._normalize_latency(latency)

        if u not in self.adjacency:
            self.adjacency[u] = {}
        if v not in self.adjacency:
            self.adjacency[v] = {}

        if v in self.adjacency[u]:
            raise ValueError(f"Já existe conexão entre '{u}' e '{v}'.")

        self.adjacency[u][v] = weight
        self.adjacency[v][u] = weight

    def update_edge(self, origin: str, destination: str, latency: int | float) -> None:
        """Atualiza a latência de uma conexão existente."""
        u = self._require_vertex(origin)
        v = self._require_vertex(destination)
        if v not in self.adjacency[u]:
            raise KeyError(f"Conexão entre '{u}' e '{v}' não encontrada.")
        weight = self._normalize_latency(latency)
        self.adjacency[u][v] = weight
        self.adjacency[v][u] = weight

    def remove_edge(self, origin: str, destination: str) -> int | float:
        """Remove uma conexão bidirecional entre dois países e retorna sua latência."""
        u = self._require_vertex(origin)
        v = self._require_vertex(destination)
        if v not in self.adjacency[u]:
            raise KeyError(f"Conexão entre '{u}' e '{v}' não encontrada.")
        weight = self.adjacency[u].pop(v)
        self.adjacency[v].pop(u, None)
        return weight

    def has_edge(self, origin: str, destination: str) -> bool:
        if not self.has_vertex(origin) or not self.has_vertex(destination):
            return False
        u = self._normalize_vertex(origin)
        v = self._normalize_vertex(destination)
        return v in self.adjacency[u]

    def get_edge_latency(self, origin: str, destination: str) -> int | float | None:
        if not self.has_edge(origin, destination):
            return None
        return self.adjacency[self._normalize_vertex(origin)][self._normalize_vertex(destination)]

    def list_edges(self) -> list[dict[str, Any]]:
        """Lista todas as arestas únicas (u < v) ordenadas."""
        edges: list[dict[str, Any]] = []
        for u in sorted(self.adjacency.keys()):
            for v in sorted(self.adjacency[u].keys()):
                if u < v:
                    edges.append(
                        {
                            "origin": u,
                            "destination": v,
                            "latency": self.adjacency[u][v],
                        }
                    )
        return edges

    @staticmethod
    def _reconstruct_path(
        parent: dict[str, str | None], target: str
    ) -> list[str]:
        path: list[str] = []
        curr: str | None = target
        while curr is not None:
            path.append(curr)
            curr = parent.get(curr)
        path.reverse()
        return path

    def bfs(self, start: str, target: str | None = None) -> dict[str, Any]:
        """
        Busca em Largura (Breadth-First Search) a partir do vértice inicial.
        Se 'target' for informado, interrompe ao encontrá-lo e retorna o caminho em saltos.
        """
        origin = self._require_vertex(start)
        goal = self._require_vertex(target) if target is not None and str(target).strip() else None

        visited: set[str] = {origin}
        parent: dict[str, str | None] = {origin: None}
        levels: dict[str, int] = {origin: 0}
        order: list[str] = []
        edges: list[dict[str, Any]] = []
        queue: deque[str] = deque([origin])
        comparisons = 0
        found = goal == origin if goal is not None else True

        while queue:
            current = queue.popleft()
            order.append(current)
            if goal is not None and current == goal:
                found = True
                break

            for neighbor, weight in self.neighbors(current):
                comparisons += 1
                if neighbor not in visited:
                    visited.add(neighbor)
                    parent[neighbor] = current
                    levels[neighbor] = levels[current] + 1
                    edges.append({"origin": current, "destination": neighbor, "latency": weight})
                    queue.append(neighbor)
                    if goal is not None and neighbor == goal:
                        found = True
                        order.append(neighbor)
                        queue.clear()
                        break

        path = self._reconstruct_path(parent, goal) if (goal is not None and found) else []
        self.last_comparisons = comparisons
        self.last_algorithm = "BFS"

        return {
            "algorithm": "BFS",
            "origin": origin,
            "target": goal,
            "found": found,
            "order": order,
            "levels": levels,
            "edges": edges,
            "path": path,
            "hops": max(0, len(path) - 1) if path else None,
            "comparisons": comparisons,
        }

    def dfs(self, start: str, target: str | None = None) -> dict[str, Any]:
        """
        Busca em Profundidade (Depth-First Search) a partir do vértice inicial.
        Se 'target' for informado, interrompe ao encontrá-lo e retorna o caminho descoberto.
        """
        origin = self._require_vertex(start)
        goal = self._require_vertex(target) if target is not None and str(target).strip() else None

        visited: set[str] = set()
        parent: dict[str, str | None] = {origin: None}
        order: list[str] = []
        edges: list[dict[str, Any]] = []
        comparisons = 0
        found = False

        def _visit(node: str) -> bool:
            nonlocal comparisons, found
            visited.add(node)
            order.append(node)
            if goal is not None and node == goal:
                found = True
                return True

            for neighbor, weight in self.neighbors(node):
                comparisons += 1
                if neighbor not in visited:
                    parent[neighbor] = node
                    edges.append({"origin": node, "destination": neighbor, "latency": weight})
                    if _visit(neighbor):
                        return True
            return False

        _visit(origin)
        if goal is None:
            found = True

        path = self._reconstruct_path(parent, goal) if (goal is not None and found) else []
        self.last_comparisons = comparisons
        self.last_algorithm = "DFS"

        return {
            "algorithm": "DFS",
            "origin": origin,
            "target": goal,
            "found": found,
            "order": order,
            "edges": edges,
            "path": path,
            "hops": max(0, len(path) - 1) if path else None,
            "comparisons": comparisons,
        }

    def dijkstra(self, origin: str, destination: str) -> dict[str, Any]:
        """
        Calcula a rota de menor latência acumulada entre origem e destino
        utilizando o algoritmo de Dijkstra com fila de prioridade (min-heap).
        """
        start = self._require_vertex(origin)
        goal = self._require_vertex(destination)

        if start == goal:
            self.last_comparisons = 0
            self.last_algorithm = "Dijkstra"
            return {
                "algorithm": "Dijkstra",
                "found": True,
                "origin": start,
                "destination": goal,
                "path": [start],
                "segments": [],
                "total_latency": 0,
                "hops": 0,
                "visited_order": [start],
                "comparisons": 0,
            }

        distances: dict[str, float] = {v: math.inf for v in self.adjacency}
        distances[start] = 0
        previous: dict[str, str | None] = {start: None}
        visited: set[str] = set()
        visited_order: list[str] = []
        heap: list[tuple[float, str]] = [(0, start)]
        comparisons = 0

        while heap:
            current_dist, current = heapq.heappop(heap)
            if current in visited:
                continue
            visited.add(current)
            visited_order.append(current)

            if current == goal:
                break

            if current_dist > distances[current]:
                continue

            for neighbor, weight in self.neighbors(current):
                comparisons += 1
                if neighbor in visited:
                    continue
                candidate = current_dist + weight
                if candidate < distances[neighbor]:
                    distances[neighbor] = candidate
                    previous[neighbor] = current
                    heapq.heappush(heap, (candidate, neighbor))

        self.last_comparisons = comparisons
        self.last_algorithm = "Dijkstra"

        if not math.isfinite(distances[goal]):
            return {
                "algorithm": "Dijkstra",
                "found": False,
                "origin": start,
                "destination": goal,
                "path": [],
                "segments": [],
                "total_latency": None,
                "hops": None,
                "visited_order": visited_order,
                "comparisons": comparisons,
            }

        path = self._reconstruct_path(previous, goal)
        segments: list[dict[str, Any]] = []
        for idx in range(len(path) - 1):
            u, v = path[idx], path[idx + 1]
            segments.append(
                {
                    "origin": u,
                    "destination": v,
                    "latency": self.adjacency[u][v],
                }
            )

        raw_total = distances[goal]
        total_latency: int | float = (
            int(raw_total) if float(raw_total).is_integer() else round(raw_total, 2)
        )

        return {
            "algorithm": "Dijkstra",
            "found": True,
            "origin": start,
            "destination": goal,
            "path": path,
            "segments": segments,
            "total_latency": total_latency,
            "hops": len(segments),
            "visited_order": visited_order,
            "comparisons": comparisons,
        }

    def shortest_itinerary(self, stops: list[str]) -> dict[str, Any]:
        """
        Calcula o menor caminho acumulado via Dijkstra passando por uma sequência de destinos.
        """
        normalized = [self._normalize_vertex(code) for code in stops if str(code).strip()]
        if len(normalized) < 2:
            return {
                "valid": False,
                "complete": False,
                "stops": normalized,
                "legs": [],
                "full_path": normalized,
                "total_latency": 0 if len(normalized) == 1 else None,
                "total_hops": 0,
                "total_comparisons": 0,
                "disconnected_legs": [],
            }

        legs: list[dict[str, Any]] = []
        disconnected: list[dict[str, str]] = []
        full_path: list[str] = [normalized[0]]
        total_latency: float = 0
        total_hops = 0
        total_comparisons = 0
        complete = True

        for idx in range(len(normalized) - 1):
            u, v = normalized[idx], normalized[idx + 1]
            if not self.has_vertex(u) or not self.has_vertex(v):
                complete = False
                disconnected.append({"origin": u, "destination": v})
                legs.append(
                    {
                        "origin": u,
                        "destination": v,
                        "found": False,
                        "path": [],
                        "segments": [],
                        "total_latency": None,
                        "hops": None,
                    }
                )
                continue

            result = self.dijkstra(u, v)
            total_comparisons += result["comparisons"]
            legs.append(result)
            if not result["found"]:
                complete = False
                disconnected.append({"origin": u, "destination": v})
            else:
                total_latency += result["total_latency"] or 0
                total_hops += result["hops"] or 0
                full_path.extend(result["path"][1:])

        final_latency: int | float | None = None
        if complete:
            final_latency = (
                int(total_latency)
                if float(total_latency).is_integer()
                else round(total_latency, 2)
            )

        return {
            "valid": True,
            "complete": complete,
            "stops": normalized,
            "legs": legs,
            "full_path": full_path,
            "total_latency": final_latency,
            "total_hops": total_hops,
            "total_comparisons": total_comparisons,
            "disconnected_legs": disconnected,
        }

    def connected_components(self) -> list[list[str]]:
        """Retorna os componentes conexos do grafo usando BFS."""
        remaining = set(self.adjacency.keys())
        components: list[list[str]] = []
        saved_comparisons = self.last_comparisons
        saved_algo = self.last_algorithm

        while remaining:
            seed = min(remaining)
            traversal = self.bfs(seed)
            component = sorted(traversal["order"])
            components.append(component)
            remaining -= set(component)

        self.last_comparisons = saved_comparisons
        self.last_algorithm = saved_algo
        return components

    def get_metrics(self) -> dict[str, Any]:
        """Retorna métricas de instrumentação do grafo para monitoramento no sistema."""
        vertices = self.list_vertices()
        edges = self.list_edges()
        num_v = len(vertices)
        num_e = len(edges)
        degrees = {v: len(self.adjacency[v]) for v in vertices}
        max_degree = max(degrees.values(), default=0)
        hub_vertices = [v for v, deg in degrees.items() if deg == max_degree and deg > 0]
        avg_degree = round((2 * num_e) / num_v, 2) if num_v > 0 else 0.0
        max_possible_edges = (num_v * (num_v - 1)) / 2
        density = round(num_e / max_possible_edges, 2) if max_possible_edges > 0 else 0.0
        components = self.connected_components() if num_v > 0 else []

        return {
            "total_vertices": num_v,
            "total_edges": num_e,
            "is_connected": len(components) == 1 if num_v > 0 else False,
            "components_count": len(components),
            "components": components,
            "avg_degree": avg_degree,
            "density": density,
            "degrees": degrees,
            "hub_vertices": hub_vertices,
            "max_degree": max_degree,
            "last_algorithm": self.last_algorithm,
            "last_comparisons": self.last_comparisons,
        }
