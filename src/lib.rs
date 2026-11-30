pub mod app_state;
pub mod models;
pub mod storage;
pub mod ui;

#[cfg(target_arch = "wasm32")]
mod wasm_app {
    use crate::app_state::{url_encode, AppState};
    use crate::models::client_service::ClientService;
    use crate::ui::format_latency;
    use std::cell::RefCell;
    use std::rc::Rc;
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;
    use web_sys::{
        Document, Element, Event, HtmlFormElement, HtmlInputElement,
        HtmlSelectElement, KeyboardEvent, SubmitEvent, Window,
    };

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = window, js_name = __initGlobalSimMap)]
        fn init_globalsim_map(countries_json: &str);
    }

    fn window_and_doc() -> (Window, Document) {
        let win = web_sys::window().expect("window deve existir");
        let doc = win.document().expect("document deve existir");
        (win, doc)
    }

    fn get_hash(win: &Window) -> String {
        let hash = win.location().hash().unwrap_or_default();
        if hash.is_empty() {
            "##/".to_string()
        } else {
            hash
        }
    }

    fn set_hash(win: &Window, new_hash: &str) {
        let current = get_hash(win);
        if current != new_hash {
            let _ = win.location().set_hash(new_hash);
        }
    }

    fn form_value(form: &Element, name: &str) -> String {
        let selector = format!(r##"[name="{name}"]"##);
        let Ok(Some(el)) = form.query_selector(&selector) else {
            return String::new();
        };
        if let Ok(input) = el.clone().dyn_into::<HtmlInputElement>() {
            return input.value();
        }
        if let Ok(select) = el.dyn_into::<HtmlSelectElement>() {
            return select.value();
        }
        String::new()
    }

    fn radio_value(form: &Element, name: &str) -> String {
        let selector = format!(r##"input[name="{name}"]:checked"##);
        let Ok(Some(el)) = form.query_selector(&selector) else {
            return String::new();
        };
        el.dyn_into::<HtmlInputElement>()
            .map(|i| i.value())
            .unwrap_or_default()
    }

    fn update_nav_active(doc: &Document, current_path: &str) {
        let Ok(links) = doc.query_selector_all(".nav-links .nav-link") else {
            return;
        };
        for i in 0..links.length() {
            if let Some(node) = links.item(i) {
                if let Ok(el) = node.dyn_into::<Element>() {
                    let href = el.get_attribute("href").unwrap_or_default();
                    let link_path = href.trim_start_matches('#');
                    let normalized = if link_path.is_empty() { "/" } else { link_path };
                    if normalized == current_path {
                        let _ = el.set_attribute("aria-current", "page");
                    } else {
                        let _ = el.remove_attribute("aria-current");
                    }
                }
            }
        }
    }

    fn render_current_view(state: &Rc<RefCell<AppState>>) {
        let (win, doc) = window_and_doc();
        let hash = get_hash(&win);
        let (html, active_path, map_json) = {
            let mut st = state.borrow_mut();
            st.render_route(&hash)
        };

        if let Some(root) = doc.get_element_by_id("app-root") {
            root.set_inner_html(&html);
        }
        update_nav_active(&doc, &active_path);

        if let Some(json) = map_json {
            init_globalsim_map(&json);
        }
    }

    fn handle_form_submit(state: &Rc<RefCell<AppState>>, form: Element) {
        let (win, _doc) = window_and_doc();
        let form_type = form.get_attribute("data-form").unwrap_or_default();

        match form_type.as_str() {
            "coverage-search" => {
                let code = form_value(&form, "codigo").trim().to_uppercase();
                set_hash(&win, &format!("##/cobertura?codigo={}", url_encode(&code)));
            }
            "itinerary-search" => {
                let itin = form_value(&form, "roteiro").trim().to_uppercase();
                set_hash(&win, &format!("##/cobertura?roteiro={}", url_encode(&itin)));
            }
            "country-create" => {
                let code = form_value(&form, "code");
                let country = form_value(&form, "country");
                let region = form_value(&form, "region");
                let provider = form_value(&form, "provider");
                let tech = form_value(&form, "tech");
                let lat = form_value(&form, "lat").trim().parse::<f64>().unwrap_or(0.0);
                let lng = form_value(&form, "lng").trim().parse::<f64>().unwrap_or(0.0);

                let mut st = state.borrow_mut();
                match st.countries.create(&code, &country, &region, &provider, &tech, lat, lng) {
                    Ok(created) => {
                        let c_clone = st.countries.clone();
                        st.network.sync_with_countries(&c_clone);
                        st.save_countries();
                        st.save_network();
                        st.set_flash(
                            "success",
                            format!(
                                "País '{} ({})' cadastrado com sucesso na Tabela Hash!",
                                created.country, created.code
                            ),
                        );
                    }
                    Err(e) => st.set_flash("error", e),
                }
                drop(st);
                render_current_view(state);
            }
            "country-update" => {
                let code = form.get_attribute("data-code").unwrap_or_else(|| form_value(&form, "code"));
                let country = form_value(&form, "country");
                let region = form_value(&form, "region");
                let provider = form_value(&form, "provider");
                let tech = form_value(&form, "tech");
                let lat = form_value(&form, "lat").trim().parse::<f64>().unwrap_or(0.0);
                let lng = form_value(&form, "lng").trim().parse::<f64>().unwrap_or(0.0);

                let mut st = state.borrow_mut();
                match st.countries.update(&code, &country, &region, &provider, &tech, lat, lng) {
                    Ok(updated) => {
                        st.save_countries();
                        st.set_flash(
                            "success",
                            format!(
                                "Dados de '{} ({})' atualizados com sucesso!",
                                updated.country, updated.code
                            ),
                        );
                    }
                    Err(e) => st.set_flash("error", e),
                }
                drop(st);
                if get_hash(&win) == "##/admin" {
                    render_current_view(state);
                } else {
                    set_hash(&win, "##/admin");
                }
            }
            "client-create" => {
                let id_raw = form_value(&form, "id");
                let name = form_value(&form, "name");
                let email = form_value(&form, "email");
                let esim = form_value(&form, "esim");
                let pacote = form_value(&form, "pacote").trim().parse::<u32>().unwrap_or(0);
                let status = form_value(&form, "status");

                let mut st = state.borrow_mut();
                match ClientService::parse_id(&id_raw)
                    .and_then(|id| st.clients.create(id, &name, &email, &esim, pacote, &status))
                {
                    Ok(created) => {
                        st.save_clients();
                        let new_hash = format!("##/clientes?id={}", created.id);
                        st.set_flash(
                            "success",
                            format!("Cliente {} cadastrado com sucesso.", created.name),
                        );
                        drop(st);
                        if get_hash(&win) == new_hash {
                            render_current_view(state);
                        } else {
                            set_hash(&win, &new_hash);
                        }
                        return;
                    }
                    Err(e) => st.set_flash("error", e),
                }
                drop(st);
                render_current_view(state);
            }
            "client-update" => {
                let id_raw = form.get_attribute("data-id").unwrap_or_else(|| form_value(&form, "id"));
                let name = form_value(&form, "name");
                let email = form_value(&form, "email");
                let esim = form_value(&form, "esim");
                let pacote = form_value(&form, "pacote").trim().parse::<u32>().unwrap_or(0);
                let status = form_value(&form, "status");

                let mut st = state.borrow_mut();
                match ClientService::parse_id(&id_raw)
                    .and_then(|id| st.clients.update(id, &name, &email, &esim, pacote, &status))
                {
                    Ok(updated) => {
                        st.save_clients();
                        let new_hash = format!("##/clientes?id={}", updated.id);
                        st.set_flash("success", "Cliente atualizado com sucesso.");
                        drop(st);
                        if get_hash(&win) == new_hash {
                            render_current_view(state);
                        } else {
                            set_hash(&win, &new_hash);
                        }
                        return;
                    }
                    Err(e) => st.set_flash("error", e),
                }
                drop(st);
                render_current_view(state);
            }
            "client-consult" => {
                let id = form_value(&form, "id").trim().to_string();
                let orig = form_value(&form, "origem").trim().to_uppercase();
                let dest = form_value(&form, "destino").trim().to_uppercase();
                let mut qs = format!("id={}", url_encode(&id));
                if !orig.is_empty() {
                    qs.push_str(&format!("&origem={}", url_encode(&orig)));
                }
                if !dest.is_empty() {
                    qs.push_str(&format!("&destino={}", url_encode(&dest)));
                }
                set_hash(&win, &format!("##/clientes?{qs}"));
            }
            "client-itinerary" => {
                let id = form_value(&form, "id").trim().to_string();
                let itin = form_value(&form, "roteiro").trim().to_string();
                set_hash(
                    &win,
                    &format!(
                        "##/clientes?id={}&roteiro={}",
                        url_encode(&id),
                        url_encode(&itin)
                    ),
                );
            }
            "network-integrated" => {
                let cid = form_value(&form, "cliente_id").trim().to_string();
                let orig = form_value(&form, "consulta_origem").trim().to_uppercase();
                let dest = form_value(&form, "consulta_destino").trim().to_uppercase();
                let new_hash = format!(
                    "##/rede?cliente_id={}&consulta_origem={}&consulta_destino={}",
                    url_encode(&cid),
                    url_encode(&orig),
                    url_encode(&dest)
                );
                if get_hash(&win) == new_hash {
                    render_current_view(state);
                } else {
                    set_hash(&win, &new_hash);
                }
            }
            "network-algo" => {
                let algo = radio_value(&form, "algoritmo");
                let orig = form_value(&form, "origem").trim().to_uppercase();
                let dest = form_value(&form, "destino").trim().to_uppercase();
                let mut qs = format!(
                    "algoritmo={}&origem={}",
                    url_encode(&algo),
                    url_encode(&orig)
                );
                if !dest.is_empty() {
                    qs.push_str(&format!("&destino={}", url_encode(&dest)));
                }
                let new_hash = format!("##/rede?{qs}");
                if get_hash(&win) == new_hash {
                    render_current_view(state);
                } else {
                    set_hash(&win, &new_hash);
                }
            }
            "edge-create" => {
                let origin = form_value(&form, "origin");
                let destination = form_value(&form, "destination");
                let latency = form_value(&form, "latency")
                    .trim()
                    .parse::<f64>()
                    .unwrap_or(0.0);

                let mut st = state.borrow_mut();
                let AppState {
                    countries, network, ..
                } = &mut *st;
                match network.add_connection(&origin, &destination, latency, countries) {
                    Ok(created) => {
                        st.save_network();
                        st.set_flash(
                            "success",
                            format!(
                                "Conexão {} ↔ {} ({} ms) cadastrada no Grafo.",
                                created.origin,
                                created.destination,
                                format_latency(created.latency)
                            ),
                        );
                    }
                    Err(e) => st.set_flash("error", e),
                }
                drop(st);
                render_current_view(state);
            }
            "edge-update" => {
                let origin = form_value(&form, "origin");
                let destination = form_value(&form, "destination");
                let latency = form_value(&form, "latency")
                    .trim()
                    .parse::<f64>()
                    .unwrap_or(0.0);

                let mut st = state.borrow_mut();
                match st.network.update_connection(&origin, &destination, latency) {
                    Ok(updated) => {
                        st.save_network();
                        st.set_flash(
                            "success",
                            format!(
                                "Latência da conexão {} ↔ {} atualizada para {} ms.",
                                updated.origin,
                                updated.destination,
                                format_latency(updated.latency)
                            ),
                        );
                    }
                    Err(e) => st.set_flash("error", e),
                }
                drop(st);
                if get_hash(&win) == "##/rede" {
                    render_current_view(state);
                } else {
                    set_hash(&win, "##/rede");
                }
            }
            _ => {}
        }
    }

    fn handle_action(state: &Rc<RefCell<AppState>>, target: &Element) {
        let (win, doc) = window_and_doc();
        let action = target.get_attribute("data-action").unwrap_or_default();

        match action.as_str() {
            "step-prev" => {
                let mut st = state.borrow_mut();
                st.active_step = (st.active_step + 2) % 3;
                drop(st);
                render_current_view(state);
            }
            "step-next" => {
                let mut st = state.borrow_mut();
                st.active_step = (st.active_step + 1) % 3;
                drop(st);
                render_current_view(state);
            }
            "step-goto" => {
                if let Some(step_str) = target.get_attribute("data-step") {
                    if let Ok(step) = step_str.parse::<usize>() {
                        state.borrow_mut().active_step = step % 3;
                        render_current_view(state);
                    }
                }
            }
            "delete-country" => {
                let code = target.get_attribute("data-code").unwrap_or_default();
                let name = target.get_attribute("data-name").unwrap_or_default();
                let confirmed = win
                    .confirm_with_message(&format!(
                        "Remover {name} ({code}) da Tabela Hash?"
                    ))
                    .unwrap_or(true);
                if !confirmed {
                    return;
                }
                let mut st = state.borrow_mut();
                match st.countries.delete(&code) {
                    Ok(removed) => {
                        st.network.remove_country_vertex(&removed.code);
                        st.save_countries();
                        st.save_network();
                        st.set_flash(
                            "success",
                            format!(
                                "País '{} ({})' removido da Tabela Hash.",
                                removed.country, removed.code
                            ),
                        );
                    }
                    Err(e) => st.set_flash("error", e),
                }
                drop(st);
                render_current_view(state);
            }
            "assign-recommendation" => {
                let id_raw = target.get_attribute("data-id").unwrap_or_default();
                let itin = target.get_attribute("data-roteiro").unwrap_or_default();
                let mut st = state.borrow_mut();
                let AppState {
                    clients, countries, ..
                } = &mut *st;
                match ClientService::parse_id(&id_raw)
                    .and_then(|cid| clients.assign_recommended_package(cid, &itin, countries))
                {
                    Ok(client) => {
                        st.save_clients();
                        st.set_flash(
                            "success",
                            format!(
                                "Pacote recomendado associado ao cliente {} e eSIM {}.",
                                client.name, client.esim
                            ),
                        );
                    }
                    Err(e) => st.set_flash("error", e),
                }
                drop(st);
                render_current_view(state);
            }
            "generate-clients" => {
                let mut st = state.borrow_mut();
                let added = st.clients.generate_clients(100);
                st.save_clients();
                st.set_flash(
                    "success",
                    format!("{added} novos clientes de demonstração inseridos na Árvore B."),
                );
                drop(st);
                render_current_view(state);
            }
            "delete-edge" => {
                let origin = target.get_attribute("data-origin").unwrap_or_default();
                let dest = target.get_attribute("data-destination").unwrap_or_default();
                let mut st = state.borrow_mut();
                match st.network.remove_connection(&origin, &dest) {
                    Ok(removed) => {
                        st.save_network();
                        st.set_flash(
                            "success",
                            format!(
                                "Conexão {} ↔ {} removida do Grafo.",
                                removed.origin, removed.destination
                            ),
                        );
                    }
                    Err(e) => st.set_flash("error", e),
                }
                drop(st);
                render_current_view(state);
            }
            "graph-zoom-out" => {
                let mut st = state.borrow_mut();
                st.graph_zoom = st.graph_zoom.saturating_sub(15).max(60);
                let z = st.graph_zoom;
                drop(st);
                apply_graph_zoom(&doc, z);
            }
            "graph-zoom-in" => {
                let mut st = state.borrow_mut();
                st.graph_zoom = (st.graph_zoom + 15).min(160);
                let z = st.graph_zoom;
                drop(st);
                apply_graph_zoom(&doc, z);
            }
            "graph-zoom-reset" => {
                state.borrow_mut().graph_zoom = 92;
                apply_graph_zoom(&doc, 92);
            }
            "inspect-node" => {
                let code = target.get_attribute("data-code").unwrap_or_default();
                let mut st = state.borrow_mut();
                let AppState {
                    countries, network, ..
                } = &mut *st;
                let vertices = network.list_vertices(countries);
                if let Some(v) = vertices.into_iter().find(|v| v.code == code) {
                    let conn_text = if v.neighbors.is_empty() {
                        "Sem conexões ativas".to_string()
                    } else {
                        v.neighbors
                            .iter()
                            .map(|nb| format!("{} ({} ms)", nb.code, format_latency(nb.latency)))
                            .collect::<Vec<_>>()
                            .join(", ")
                    };
                    let status = format!(
                        "{} ({}) · Região: {} · Grau: {} · Conexões: {}",
                        v.country, v.code, v.region, v.degree, conn_text
                    );
                    st.selected_node_status = Some(status.clone());
                    if let Some(el) = doc.get_element_by_id("graph-node-status") {
                        el.set_text_content(Some(&status));
                    }
                }
            }
            "reset-storage" => {
                let confirmed = win
                    .confirm_with_message("Restaurar todos os dados padrão (países, clientes e rede)?")
                    .unwrap_or(true);
                if confirmed {
                    state.borrow_mut().reset_all();
                    render_current_view(state);
                }
            }
            _ => {}
        }
    }

    fn apply_graph_zoom(doc: &Document, zoom: u32) {
        if let Ok(Some(svg)) = doc.query_selector(".graph-svg") {
            let _ = svg.set_attribute("style", &format!("width:{zoom}%;"));
        }
        if let Ok(Some(btn)) = doc.query_selector(r##"[data-action="graph-zoom-reset"]"##) {
            btn.set_text_content(Some(&format!("{zoom}%")));
        }
    }

    #[wasm_bindgen(start)]
    pub fn start() {
        let state = Rc::new(RefCell::new(AppState::load_from_storage()));
        let (win, doc) = window_and_doc();

        render_current_view(&state);

        // Hash routing listener
        {
            let state_cl = Rc::clone(&state);
            let cb = Closure::<dyn FnMut(Event)>::new(move |_ev: Event| {
                render_current_view(&state_cl);
            });
            let _ = win.add_event_listener_with_callback("hashchange", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        // Delegated submit listener
        {
            let state_cl = Rc::clone(&state);
            let cb = Closure::<dyn FnMut(SubmitEvent)>::new(move |ev: SubmitEvent| {
                if let Some(target) = ev.target() {
                    if let Ok(form) = target.dyn_into::<HtmlFormElement>() {
                        let el: Element = form.into();
                        if el.has_attribute("data-form") {
                            ev.prevent_default();
                            handle_form_submit(&state_cl, el);
                        }
                    }
                }
            });
            let _ = doc.add_event_listener_with_callback("submit", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        // Delegated click listener
        {
            let state_cl = Rc::clone(&state);
            let cb = Closure::<dyn FnMut(Event)>::new(move |ev: Event| {
                if let Some(target) = ev.target() {
                    if let Ok(el) = target.dyn_into::<Element>() {
                        if let Ok(Some(action_el)) = el.closest("[data-action]") {
                            handle_action(&state_cl, &action_el);
                        }
                    }
                }
            });
            let _ = doc.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        // Delegated keydown listener for SVG graph nodes (Enter / Space)
        {
            let state_cl = Rc::clone(&state);
            let cb = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ev: KeyboardEvent| {
                let key = ev.key();
                if key == "Enter" || key == " " {
                    if let Some(target) = ev.target() {
                        if let Ok(el) = target.dyn_into::<Element>() {
                            if let Ok(Some(action_el)) = el.closest(r##"[data-action="inspect-node"]"##) {
                                ev.prevent_default();
                                handle_action(&state_cl, &action_el);
                            }
                        }
                    }
                }
            });
            let _ = doc.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
            cb.forget();
        }
    }
}
