use crate::models::country::CountryRecord;
use crate::models::hash_table::HashTableMetrics;
use crate::ui::escape_html;

pub fn render_admin(
    countries: &[CountryRecord],
    editing_country: Option<&CountryRecord>,
    metrics: &HashTableMetrics<CountryRecord>,
) -> String {
    let is_editing = editing_country.is_some();
    let form_title = if let Some(c) = editing_country {
        format!("Alterar País: {}", escape_html(&c.code))
    } else {
        "Cadastrar Novo País".to_string()
    };
    let form_attr = if let Some(c) = editing_country {
        format!(r##"data-form="country-update" data-code="{}""##, escape_html(&c.code))
    } else {
        r##"data-form="country-create""##.to_string()
    };

    let code_val = editing_country.map(|c| c.code.as_str()).unwrap_or("");
    let country_val = editing_country.map(|c| c.country.as_str()).unwrap_or("");
    let region_val = editing_country.map(|c| c.region.as_str()).unwrap_or("");
    let provider_val = editing_country.map(|c| c.provider.as_str()).unwrap_or("");
    let tech_val = editing_country.map(|c| c.tech.as_str()).unwrap_or("5G");
    let lat_val = editing_country
        .map(|c| c.coordinates[0].to_string())
        .unwrap_or_else(|| "0.0".to_string());
    let lng_val = editing_country
        .map(|c| c.coordinates[1].to_string())
        .unwrap_or_else(|| "0.0".to_string());
    let readonly_attr = if is_editing { "readonly" } else { "" };

    let mut tech_options = String::new();
    for opt in ["5G", "4G LTE", "4G/5G DSS", "3G"] {
        let sel = if tech_val == opt { " selected" } else { "" };
        tech_options.push_str(&format!(
            r##"<option value="{opt}"{sel}>{opt}</option>"##
        ));
    }

    let cancel_btn = if is_editing {
        r##"<a href="#/admin" class="btn btn-outline">Cancelar Edição</a>"##
    } else {
        ""
    };
    let submit_label = if is_editing {
        "Salvar Alterações"
    } else {
        "Cadastrar na Tabela Hash"
    };

    let mut rows = String::new();
    for c in countries {
        rows.push_str(&format!(
            r##"<tr>
                <td><span class="code-pill">{code}</span></td>
                <td><strong>{country}</strong></td>
                <td>{region}</td>
                <td>{provider}</td>
                <td><span class="tech-badge">{tech}</span></td>
                <td class="actions-cell">
                    <a href="#/admin?editar={code}" class="btn-sm btn-edit">Editar</a>
                    <button type="button" class="btn-sm btn-delete" data-action="delete-country" data-code="{code}" data-name="{country}">Remover</button>
                </td>
            </tr>"##,
            code = escape_html(&c.code),
            country = escape_html(&c.country),
            region = escape_html(&c.region),
            provider = escape_html(&c.provider),
            tech = escape_html(&c.tech),
        ));
    }

    let mut buckets_html = String::new();
    for b in &metrics.buckets {
        let row_cls = if b.has_collision {
            "bucket-collision"
        } else if b.count == 0 {
            "bucket-empty"
        } else {
            ""
        };
        let chain_html = if b.count == 0 {
            r##"<span class="null-node">None (Vazio)</span>"##.to_string()
        } else {
            let mut nodes_str = String::new();
            for (idx, item) in b.items.iter().enumerate() {
                if idx > 0 {
                    nodes_str.push_str(r##"<span class="chain-arrow">→</span>"##);
                }
                nodes_str.push_str(&format!(
                    r##"<div class="hash-node"><strong>{code}</strong><span>{country}</span></div>"##,
                    code = escape_html(&item.code),
                    country = escape_html(&item.country),
                ));
            }
            nodes_str
        };
        let status_html = if b.has_collision {
            format!(r##"<span class="collision-tag">Colisão ({} nós)</span>"##, b.count)
        } else if b.count == 1 {
            r##"<span class="ok-tag">1 nó</span>"##.to_string()
        } else {
            String::new()
        };

        buckets_html.push_str(&format!(
            r##"<div class="bucket-row {row_cls}">
                <div class="bucket-index">Bucket [{idx}]</div>
                <div class="bucket-chain">{chain_html}</div>
                <div class="bucket-status">{status_html}</div>
            </div>"##,
            row_cls = row_cls,
            idx = b.index,
            chain_html = chain_html,
            status_html = status_html,
        ));
    }

    format!(
        r##"<div class="page-header" style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:12px;">
    <div>
        <h1>Gerenciamento de Países &amp; Tabela Hash</h1>
        <p class="text-muted">Cadastre, altere ou remova países atendidos e observe o estado interno dos buckets em tempo real.</p>
    </div>
    <button type="button" class="btn btn-outline" data-action="reset-storage">Restaurar Dados Padrão</button>
</div>

<div class="grid-admin">
    <section class="card">
        <h2>{form_title}</h2>
        <form {form_attr} class="stack-form">
            <div class="form-group">
                <label for="code-input">Código ISO (Chave da Tabela Hash)</label>
                <input type="text" id="code-input" name="code" maxlength="3" placeholder="Ex: DE, AR, AU" value="{code_val}" class="input-field" {readonly_attr} required>
            </div>
            <div class="form-group">
                <label for="country-input">Nome do País</label>
                <input type="text" id="country-input" name="country" placeholder="Ex: Alemanha" value="{country_val}" class="input-field" required>
            </div>
            <div class="form-group">
                <label for="region-input">Região / Continente</label>
                <input type="text" id="region-input" name="region" placeholder="Ex: Europa, América, Ásia" value="{region_val}" class="input-field" required>
            </div>
            <div class="form-group">
                <label for="provider-input">Operadora Local</label>
                <input type="text" id="provider-input" name="provider" placeholder="Ex: Deutsche Telekom" value="{provider_val}" class="input-field" required>
            </div>
            <div class="form-group">
                <label for="tech-input">Tecnologia</label>
                <select id="tech-input" name="tech" class="input-field" required>{tech_options}</select>
            </div>
            <div class="form-row-2">
                <div class="form-group">
                    <label for="lat-input">Latitude</label>
                    <input type="number" step="any" id="lat-input" name="lat" placeholder="-14.235" value="{lat_val}" class="input-field" required>
                </div>
                <div class="form-group">
                    <label for="lng-input">Longitude</label>
                    <input type="number" step="any" id="lng-input" name="lng" placeholder="-51.925" value="{lng_val}" class="input-field" required>
                </div>
            </div>
            <small class="text-muted">Dica: Você pode clicar no mapa abaixo para preencher Latitude e Longitude automaticamente.</small>
            <div class="form-actions">
                <button type="submit" class="btn btn-primary">{submit_label}</button>
                {cancel_btn}
            </div>
        </form>
    </section>

    <section class="card">
        <h2>Países Registrados ({countries_len})</h2>
        <div class="table-responsive">
            <table class="data-table">
                <thead>
                    <tr>
                        <th>Chave</th>
                        <th>País</th>
                        <th>Região</th>
                        <th>Operadora</th>
                        <th>Tec.</th>
                        <th>Ações</th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
    </section>
</div>

<section class="card">
    <div class="card-title-row">
        <h2>Instrumentação da Tabela Hash (Encadeamento Externo)</h2>
        <span class="badge-diff">Análise de Estrutura</span>
    </div>
    <div class="metrics-grid">
        <div class="metric-card"><span class="metric-title">Capacidade (M)</span><strong class="metric-number">{cap} buckets</strong></div>
        <div class="metric-card"><span class="metric-title">Registros (N)</span><strong class="metric-number">{size} países</strong></div>
        <div class="metric-card"><span class="metric-title">Fator de Carga (α = N/M)</span><strong class="metric-number">{load_factor:.2}</strong></div>
        <div class="metric-card"><span class="metric-title">Buckets Ocupados</span><strong class="metric-number">{used} / {cap}</strong></div>
        <div class="metric-card"><span class="metric-title">Colisões Ativas</span><strong class="metric-number">{active_coll}</strong></div>
        <div class="metric-card"><span class="metric-title">Comparações (Última Busca)</span><strong class="metric-number">{last_comp}</strong></div>
    </div>
    <h3>Distribuição dos Buckets em Memória</h3>
    <div class="buckets-container">{buckets_html}</div>
</section>

<section class="card">
    <div class="card-title-row">
        <h2>Mapa Auxiliar de Coordenadas</h2>
        <span class="text-muted">Clique em qualquer ponto do mapa para preencher Latitude e Longitude no formulário</span>
    </div>
    <div id="map-preview" class="map-container"></div>
</section>"##,
        form_title = form_title,
        form_attr = form_attr,
        code_val = escape_html(code_val),
        country_val = escape_html(country_val),
        region_val = escape_html(region_val),
        provider_val = escape_html(provider_val),
        lat_val = escape_html(&lat_val),
        lng_val = escape_html(&lng_val),
        readonly_attr = readonly_attr,
        tech_options = tech_options,
        submit_label = submit_label,
        cancel_btn = cancel_btn,
        countries_len = countries.len(),
        rows = rows,
        cap = metrics.capacity,
        size = metrics.size,
        load_factor = metrics.load_factor,
        used = metrics.used_buckets,
        active_coll = metrics.active_collisions,
        last_comp = metrics.last_search_comparisons,
        buckets_html = buckets_html,
    )
}
