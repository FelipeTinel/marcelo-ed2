from flask import Blueprint, current_app, flash, redirect, render_template, request, url_for

network_bp = Blueprint("network", __name__, url_prefix="/rede")


def services():
    return (
        current_app.extensions["network"],
        current_app.extensions["clients"],
        current_app.extensions["countries"],
    )


def _error_message(err: Exception) -> str:
    if isinstance(err, KeyError) and err.args:
        return str(err.args[0])
    return str(err)


@network_bp.get("/")
def dashboard():
    network, clients, countries = services()

    algo = request.args.get("algoritmo", "dijkstra").strip().lower()
    if algo not in ("dijkstra", "bfs", "dfs"):
        algo = "dijkstra"

    origin = request.args.get("origem", "").strip().upper()
    destination = request.args.get("destino", "").strip().upper()

    client_id = request.args.get("cliente_id", "").strip()
    consulta_origem = request.args.get("consulta_origem", "").strip().upper()
    consulta_destino = request.args.get("consulta_destino", "").strip().upper()

    edit_origin = request.args.get("editar_origem", "").strip().upper()
    edit_destination = request.args.get("editar_destino", "").strip().upper()

    editing_edge = None
    if edit_origin and edit_destination:
        latency = network.graph.get_edge_latency(edit_origin, edit_destination)
        if latency is not None:
            editing_edge = {
                "origin": edit_origin,
                "destination": edit_destination,
                "latency": latency,
            }

    algo_result = None
    algo_error = None
    if origin:
        try:
            if algo == "bfs":
                algo_result = network.run_bfs(origin, destination or None)
            elif algo == "dfs":
                algo_result = network.run_dfs(origin, destination or None)
            else:
                if not destination:
                    raise ValueError("Informe origem e destino para calcular a rota com Dijkstra.")
                algo_result = network.shortest_route(origin, destination)
        except (ValueError, KeyError) as err:
            algo_error = _error_message(err)

    integrated_result = None
    integrated_error = None
    if client_id or consulta_origem or consulta_destino:
        try:
            if not (client_id and consulta_origem and consulta_destino):
                raise ValueError("Informe ID do cliente, país de origem e país de destino.")
            integrated_result = network.consult_integrated_connectivity(
                client_id,
                consulta_origem,
                consulta_destino,
                clients,
                countries,
            )
        except (ValueError, KeyError) as err:
            integrated_error = _error_message(err)

    vertices = network.list_vertices()
    connections = network.list_connections()
    metrics = network.get_instrumentation()
    graph_payload = network.get_graph_payload()

    return render_template(
        "network.html",
        vertices=vertices,
        connections=connections,
        metrics=metrics,
        graph_payload=graph_payload,
        algo=algo,
        origin=origin,
        destination=destination,
        algo_result=algo_result,
        algo_error=algo_error,
        client_id=client_id,
        consulta_origem=consulta_origem,
        consulta_destino=consulta_destino,
        integrated_result=integrated_result,
        integrated_error=integrated_error,
        editing_edge=editing_edge,
    )


@network_bp.post("/conexoes/criar")
def create_connection():
    network, _, _ = services()
    origin = request.form.get("origin", "")
    destination = request.form.get("destination", "")
    latency = request.form.get("latency", "")
    try:
        created = network.add_connection(origin, destination, latency)
        flash(
            f"Conexão {created['origin']} ↔ {created['destination']} "
            f"({created['latency']} ms) cadastrada no Grafo e salva no JSON.",
            "success",
        )
    except (ValueError, KeyError, OSError) as err:
        flash(_error_message(err), "error")
    return redirect(url_for("network.dashboard"))


@network_bp.post("/conexoes/atualizar")
def update_connection():
    network, _, _ = services()
    origin = request.form.get("origin", "")
    destination = request.form.get("destination", "")
    latency = request.form.get("latency", "")
    try:
        updated = network.update_connection(origin, destination, latency)
        flash(
            f"Latência da conexão {updated['origin']} ↔ {updated['destination']} "
            f"atualizada para {updated['latency']} ms.",
            "success",
        )
    except (ValueError, KeyError, OSError) as err:
        flash(_error_message(err), "error")
    return redirect(url_for("network.dashboard"))


@network_bp.post("/conexoes/remover")
def remove_connection():
    network, _, _ = services()
    origin = request.form.get("origin", "")
    destination = request.form.get("destination", "")
    try:
        removed = network.remove_connection(origin, destination)
        flash(
            f"Conexão {removed['origin']} ↔ {removed['destination']} removida do Grafo.",
            "success",
        )
    except (ValueError, KeyError, OSError) as err:
        flash(_error_message(err), "error")
    return redirect(url_for("network.dashboard"))
