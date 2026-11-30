import json
import pytest

from app.models.client_service import ClientModel
from app.models.country import CountryModel
from app.models.graph import Graph
from app.models.network_service import NetworkModel
from app.repository.client_repository import ClientRepository
from app.repository.country_repository import CountryRepository
from app.repository.network_repository import NetworkRepository
from run import create_app


DEFAULT_TOPOLOGY = {
    "vertices": ["BR", "CA", "ES", "FR", "IT", "JP", "PT", "US"],
    "edges": [
        {"origin": "BR", "destination": "US", "latency": 80},
        {"origin": "BR", "destination": "PT", "latency": 120},
        {"origin": "US", "destination": "CA", "latency": 20},
        {"origin": "PT", "destination": "ES", "latency": 30},
        {"origin": "PT", "destination": "FR", "latency": 40},
        {"origin": "CA", "destination": "JP", "latency": 110},
        {"origin": "FR", "destination": "IT", "latency": 25},
    ],
}


def build_default_graph() -> Graph:
    graph = Graph()
    for code in DEFAULT_TOPOLOGY["vertices"]:
        graph.add_vertex(code)
    for edge in DEFAULT_TOPOLOGY["edges"]:
        graph.add_edge(edge["origin"], edge["destination"], edge["latency"])
    return graph


@pytest.fixture
def countries(tmp_path):
    model = CountryModel(CountryRepository(tmp_path / "countries.json"))
    sample = [
        ("BR", "Brasil", "América"),
        ("US", "Estados Unidos", "América"),
        ("CA", "Canadá", "América"),
        ("PT", "Portugal", "Europa"),
        ("ES", "Espanha", "Europa"),
        ("FR", "França", "Europa"),
        ("IT", "Itália", "Europa"),
        ("JP", "Japão", "Ásia"),
    ]
    for code, name, region in sample:
        model.create(code, dict(country=name, region=region, provider="Operadora", tech="5G"))
    return model


@pytest.fixture
def clients(tmp_path):
    service = ClientModel(ClientRepository(tmp_path / "clients.json"))
    service.create(
        {
            "id": 58372,
            "name": "Maria Silva",
            "email": "maria@example.com",
            "esim": "ESIM-83921",
            "pacote": 102,
            "status": "ativo",
        }
    )
    return service


@pytest.fixture
def network(tmp_path, countries):
    filepath = tmp_path / "network.json"
    filepath.write_text(json.dumps(DEFAULT_TOPOLOGY), encoding="utf-8")
    return NetworkModel(NetworkRepository(filepath), countries=countries)


def test_graph_vertices_edges_and_validations():
    graph = build_default_graph()
    assert graph.list_vertices() == ["BR", "CA", "ES", "FR", "IT", "JP", "PT", "US"]
    assert len(graph.list_edges()) == 7

    metrics = graph.get_metrics()
    assert metrics["total_vertices"] == 8
    assert metrics["total_edges"] == 7
    assert metrics["is_connected"] is True
    assert metrics["components_count"] == 1
    assert metrics["hub_vertices"] == ["PT"]
    assert metrics["max_degree"] == 3

    with pytest.raises(ValueError):
        graph.add_edge("BR", "BR", 10)
    with pytest.raises(ValueError):
        graph.add_edge("BR", "US", 50)
    with pytest.raises(ValueError):
        graph.add_edge("BR", "IT", 0)
    with pytest.raises(ValueError):
        graph.add_edge("BR", "IT", -15)

    graph.update_edge("br", "us", 65)
    assert graph.get_edge_latency("US", "BR") == 65
    assert graph.remove_edge("BR", "US") == 65
    assert graph.has_edge("BR", "US") is False

    # Sem BR-US e BR-PT, a rede fica com 3 componentes: {BR}, {US, CA, JP} e {PT, ES, FR, IT}
    graph.remove_edge("BR", "PT")
    disconnected_metrics = graph.get_metrics()
    assert disconnected_metrics["is_connected"] is False
    assert disconnected_metrics["components_count"] == 3


def test_graph_bfs_and_dfs_traversal_and_target():
    graph = build_default_graph()

    bfs_all = graph.bfs("br")
    assert bfs_all["order"] == ["BR", "PT", "US", "ES", "FR", "CA", "IT", "JP"]
    assert bfs_all["levels"]["IT"] == 3

    bfs_target = graph.bfs("BR", "IT")
    assert bfs_target["found"] is True
    assert bfs_target["path"] == ["BR", "PT", "FR", "IT"]
    assert bfs_target["hops"] == 3

    dfs_all = graph.dfs("BR")
    assert dfs_all["order"] == ["BR", "PT", "ES", "FR", "IT", "US", "CA", "JP"]

    dfs_target = graph.dfs("BR", "JP")
    assert dfs_target["found"] is True
    assert dfs_target["path"] == ["BR", "US", "CA", "JP"]

    graph.remove_edge("FR", "IT")
    assert graph.bfs("BR", "IT")["found"] is False
    assert graph.dfs("BR", "IT")["found"] is False


def test_graph_dijkstra_shortest_latency_and_recalculation():
    graph = build_default_graph()

    route = graph.dijkstra("BR", "IT")
    assert route["found"] is True
    assert route["path"] == ["BR", "PT", "FR", "IT"]
    assert route["total_latency"] == 185
    assert route["hops"] == 3

    route_jp = graph.dijkstra("BR", "JP")
    assert route_jp["found"] is True
    assert route_jp["path"] == ["BR", "US", "CA", "JP"]
    assert route_jp["total_latency"] == 210

    # Adiciona atalho menor entre US e FR: BR(80)->US(40)->FR(25)->IT = 145 ms
    graph.add_edge("US", "FR", 40)
    faster = graph.dijkstra("BR", "IT")
    assert faster["path"] == ["BR", "US", "FR", "IT"]
    assert faster["total_latency"] == 145

    # Simula falha na conexão FR-IT tornando IT inalcançável
    graph.remove_edge("FR", "IT")
    unreachable = graph.dijkstra("BR", "IT")
    assert unreachable["found"] is False
    assert unreachable["total_latency"] is None


def test_network_persistence_and_rollback_on_save_error(tmp_path, countries, monkeypatch):
    filepath = tmp_path / "network.json"
    filepath.write_text(json.dumps(DEFAULT_TOPOLOGY), encoding="utf-8")
    repo = NetworkRepository(filepath)
    service = NetworkModel(repo, countries=countries)

    service.add_connection("ES", "IT", 55)
    reloaded = NetworkModel(NetworkRepository(filepath), countries=countries)
    assert reloaded.graph.get_edge_latency("ES", "IT") == 55

    # Falha ao gravar não deve deixar alteração parcial em memória
    def fail(_):
        raise OSError("Erro de disco")

    monkeypatch.setattr(reloaded.repository, "save", fail)
    with pytest.raises(OSError):
        reloaded.add_connection("BR", "JP", 250)
    assert reloaded.graph.has_edge("BR", "JP") is False


def test_integrated_three_structures_and_itinerary(network, clients, countries):
    result = network.consult_integrated_connectivity(58372, "br", "it", clients, countries)
    assert result["client"].name == "Maria Silva"
    assert result["can_connect"] is True
    assert result["route"]["found"] is True
    assert result["route"]["path"] == ["BR", "PT", "FR", "IT"]
    assert result["route"]["route_label"] == "Brasil → Portugal → França → Itália"
    assert result["route"]["total_latency"] == 185
    assert result["tree_comparisons"] > 0
    assert result["hash_comparisons"] > 0
    assert result["graph_comparisons"] > 0

    uncovered = network.consult_integrated_connectivity(58372, "BR", "XX", clients, countries)
    assert uncovered["country"] is None
    assert uncovered["route"]["found"] is False

    with pytest.raises(KeyError):
        network.consult_integrated_connectivity(99999, "BR", "IT", clients, countries)

    itinerary = network.calculate_itinerary_latency(["PT", "ES", "FR", "IT"])
    assert itinerary["valid"] is True
    assert itinerary["complete"] is True
    assert itinerary["total_latency"] == 125
    assert itinerary["full_path"] == ["PT", "ES", "PT", "FR", "IT"]


def test_network_web_routes_and_full_integration(tmp_path, countries):
    network_file = tmp_path / "web-network.json"
    network_file.write_text(json.dumps(DEFAULT_TOPOLOGY), encoding="utf-8")
    app = create_app(
        {
            "TESTING": True,
            "CLIENTS_FILE": str(tmp_path / "web-clients.json"),
            "NETWORK_FILE": str(network_file),
            "COUNTRY_SERVICE": countries,
        }
    )
    browser = app.test_client()

    browser.post(
        "/clientes/criar",
        data={
            "id": 58372,
            "name": "Maria Silva",
            "email": "maria@example.com",
            "esim": "ESIM-83921",
            "pacote": 102,
            "status": "ativo",
        },
    )

    page = browser.get("/rede/")
    assert page.status_code == 200
    assert "Rede Internacional" in page.text

    dijkstra_res = browser.get("/rede/?algoritmo=dijkstra&origem=BR&destino=IT")
    assert dijkstra_res.status_code == 200
    assert "Brasil → Portugal → França → Itália" in dijkstra_res.text
    assert "185 ms" in dijkstra_res.text

    bfs_res = browser.get("/rede/?algoritmo=bfs&origem=BR")
    assert bfs_res.status_code == 200
    assert "BR → PT → US → ES → FR → CA → IT → JP" in bfs_res.text

    dfs_res = browser.get("/rede/?algoritmo=dfs&origem=BR")
    assert dfs_res.status_code == 200
    assert "BR → PT → ES → FR → IT → US → CA → JP" in dfs_res.text

    integrated = browser.get("/rede/?cliente_id=58372&consulta_origem=BR&consulta_destino=IT")
    assert integrated.status_code == 200
    assert "Maria Silva" in integrated.text
    assert "CONEXÃO LIBERADA" in integrated.text
    assert "185 ms" in integrated.text

    # POST/Redirect/Get para criar, editar e remover conexões
    assert (
        browser.post(
            "/rede/conexoes/criar",
            data={"origin": "ES", "destination": "FR", "latency": "20"},
        ).status_code
        == 302
    )
    assert app.extensions["network"].graph.get_edge_latency("ES", "FR") == 20

    assert (
        browser.post(
            "/rede/conexoes/atualizar",
            data={"origin": "ES", "destination": "FR", "latency": "15"},
        ).status_code
        == 302
    )
    assert app.extensions["network"].graph.get_edge_latency("ES", "FR") == 15

    assert (
        browser.post(
            "/rede/conexoes/remover",
            data={"origin": "ES", "destination": "FR"},
        ).status_code
        == 302
    )
    assert app.extensions["network"].graph.has_edge("ES", "FR") is False

    # Integração em /clientes/ e /cobertura
    client_route = browser.get("/clientes/?id=58372&origem=BR&destino=IT")
    assert client_route.status_code == 200
    assert "185 ms" in client_route.text

    coverage_itinerary = browser.get("/cobertura?roteiro=PT,ES,FR,IT")
    assert coverage_itinerary.status_code == 200
    assert "125 ms" in coverage_itinerary.text

    credits_page = browser.get("/creditos")
    assert credits_page.status_code == 200
    assert "Marcelo Líryo" in credits_page.text
    assert "Estudante de SI da UNEB" in credits_page.text
    assert "https://www.linkedin.com/in/marceloliryo/" in credits_page.text
    assert "Janderson Blanki" in credits_page.text
