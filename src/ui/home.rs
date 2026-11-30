use crate::models::packages::Package;
use crate::ui::escape_html;

pub fn render_home(
    countries_count: usize,
    clients_count: usize,
    packages: &[Package],
    active_step: usize,
) -> String {
    let mut packages_html = String::new();
    for pkg in packages {
        let pkg_variant = match pkg.code {
            301 => "pkg-global",
            102 => "pkg-europa-plus",
            202 => "pkg-america-plus",
            _ => "pkg-basic",
        };
        let pkg_region = match pkg.code {
            301 => "Mundial",
            101 | 102 => "Europa",
            _ => "América",
        };
        let pkg_sample = match pkg.code {
            301 => "BR,PT,JP",
            102 => "PT,ES,FR,IT",
            101 => "PT,IT",
            202 => "BR,US,CA",
            _ => "BR,US",
        };
        let badge = match pkg.code {
            102 => r##"<span class="pkg-badge">Mais popular</span>"##,
            202 => r##"<span class="pkg-badge pkg-badge-emerald">Melhor custo-benefício</span>"##,
            301 => r##"<span class="pkg-badge pkg-badge-gold">Cobertura total</span>"##,
            _ => "",
        };

        packages_html.push_str(&format!(
            r##"<article class="pkg-card {pkg_variant}">
                <div class="pkg-top">
                    <span class="pkg-region">{pkg_region}</span>
                    {badge}
                </div>
                <small class="pkg-code">Código #{code}</small>
                <h3>{name}</h3>
                <p class="pkg-data">{data}</p>
                <p class="pkg-validity">Validade: {validity}</p>
                <a href="#/cobertura?roteiro={sample}" class="pkg-cta">Testar roteiro &#8594;</a>
            </article>"##,
            pkg_variant = pkg_variant,
            pkg_region = pkg_region,
            badge = badge,
            code = pkg.code,
            name = escape_html(&pkg.name),
            data = escape_html(&pkg.data),
            validity = escape_html(&pkg.validity),
            sample = pkg_sample,
        ));
    }

    let step_titles = ["01 · Roteiro", "02 · eSIM", "03 · Conexão"];
    let mut dots_html = String::new();
    for (idx, label) in step_titles.iter().enumerate() {
        let active_cls = if idx == active_step { " is-active" } else { "" };
        let selected = if idx == active_step { "true" } else { "false" };
        dots_html.push_str(&format!(
            r##"<button type="button" class="stepper-dot{active_cls}" data-action="step-goto" data-step="{idx}" role="tab" aria-selected="{selected}">{label}</button>"##,
            active_cls = active_cls,
            idx = idx,
            selected = selected,
            label = label
        ));
    }

    let slides = [
        (
            "Etapa 01",
            "Consulte seu roteiro",
            "Informe os códigos dos países da viagem na Tabela Hash e descubra na hora a cobertura e o pacote ideal.",
        ),
        (
            "Etapa 02",
            "Ative seu eSIM digital",
            "Receba seu código <code>ESIM-XXXXX</code> sem trocar de chip físico e associe o plano escolhido ao seu cadastro.",
        ),
        (
            "Etapa 03",
            "Conecte-se em 5G ao pousar",
            "Assim que desembarcar, seu aparelho se conecta automaticamente à operadora parceira local sem tarifas surpresa.",
        ),
    ];

    let mut slides_html = String::new();
    for (idx, (num, title, desc)) in slides.iter().enumerate() {
        let active_cls = if idx == active_step { " is-active" } else { "" };
        let hidden_attr = if idx == active_step { "" } else { " hidden" };
        slides_html.push_str(&format!(
            r##"<div class="step-slide{active_cls}"{hidden_attr}>
                <span class="step-num">{num}</span>
                <h3>{title}</h3>
                <p class="text-muted">{desc}</p>
            </div>"##,
        ));
    }

    let progress_pct = ((active_step + 1) * 100) / slides.len();

    format!(
        r##"<section class="landing-hero">
    <div class="landing-hero-copy">
        <span class="landing-eyebrow">Conectividade Global 5G · Rust + WebAssembly</span>
        <h1>Internet internacional sem fronteiras, direto no seu eSIM.</h1>
        <p>
            A <strong>GlobalSIM</strong> conecta viajantes às melhores operadoras locais em minutos —
            sem chip físico, sem filas no aeroporto e sem cobranças surpresa de roaming.
        </p>
        <div class="landing-actions">
            <a href="#/cobertura" class="btn btn-primary">Consultar Cobertura</a>
            <a href="#/clientes" class="btn btn-outline btn-light-outline">Clientes &amp; eSIMs</a>
            <a href="#/rede" class="btn btn-outline btn-light-outline">Rede &amp; Rotas</a>
        </div>
        <div class="landing-badges">
            <span>Ativação em 2 min</span>
            <span>100% digital</span>
            <span>Operadoras Tier-1</span>
        </div>
    </div>

    <aside class="esim-showcase" aria-label="Prévia decorativa de eSIM ativo">
        <div class="esim-showcase-top">
            <span class="esim-chip-tag">eSIM Digital</span>
            <span class="status-pill status-ok">5G ATIVO</span>
        </div>
        <div class="esim-code">ESIM-83921</div>
        <p class="esim-plan">Plano Global · 20 GB · 30 dias</p>
        <div class="esim-meta-row">
            <div><small>Destinos</small><strong>BR · PT · IT · JP</strong></div>
            <div><small>Sinal</small><strong>TIM / Orange / NTT</strong></div>
        </div>
    </aside>
</section>

<section class="trust-bar" aria-label="Indicadores da GlobalSIM">
    <div class="trust-item">
        <span class="trust-icon" aria-hidden="true">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M2 12h20"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>
        </span>
        <strong>{countries_count}</strong>
        <span>Países com cobertura</span>
    </div>
    <div class="trust-item">
        <span class="trust-icon" aria-hidden="true">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="2" width="12" height="20" rx="2"/><path d="M10 18h4"/><path d="M9 7h6v5H9z"/></svg>
        </span>
        <strong>{clients_count}</strong>
        <span>Clientes e eSIMs ativos</span>
    </div>
    <div class="trust-item">
        <span class="trust-icon" aria-hidden="true">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2 2 7l10 5 10-5-10-5z"/><path d="m2 17 10 5 10-5"/><path d="m2 12 10 5 10-5"/></svg>
        </span>
        <strong>{pkg_len}</strong>
        <span>Planos regionais e global</span>
    </div>
    <div class="trust-item">
        <span class="trust-icon" aria-hidden="true">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/><path d="m9 12 2 2 4-4"/></svg>
        </span>
        <strong>24/7</strong>
        <span>Suporte ao viajante</span>
    </div>
</section>

<section class="card about-featured">
    <span class="about-eyebrow">Quem Somos</span>
    <h2>Sobre a GlobalSIM</h2>
    <p class="about-lead">
        A <strong>GlobalSIM</strong> nasceu para eliminar o estresse de buscar Wi-Fi público e as faturas imprevisíveis de roaming internacional.
        Oferecemos acesso móvel 5G instantâneo via <strong>eSIM digital</strong> para viajantes a lazer ou trabalho, conectando você diretamente às principais operadoras locais do destino.
    </p>
    <p class="about-sub">
        Do planejamento do roteiro à ativação da linha, unimos transparência nas franquias, cobertura multi-regional e gestão em tempo real — executando Tabela Hash, Árvore B e Grafos diretamente no navegador em <strong>Rust + WebAssembly</strong>.
    </p>
    <div class="about-pillars">
        <div class="about-pillar">
            <strong>Sem roaming surpresa</strong>
            <span>Franquia fechada de 5 GB a 20 GB com validade clara de 15 ou 30 dias.</span>
        </div>
        <div class="about-pillar">
            <strong>Roteiro inteligente</strong>
            <span>Recomendação automática do pacote ideal a partir dos países da sua viagem.</span>
        </div>
        <div class="about-pillar">
            <strong>Parcerias Tier-1 em 5G</strong>
            <span>Conexão direta via TIM, Orange, Movistar, T-Mobile, Vivo e NTT Docomo.</span>
        </div>
    </div>
</section>

<section class="card how-card landing-how">
    <div class="card-title-row">
        <h2>Como funciona</h2>
        <div class="stepper-controls" role="group" aria-label="Navegar etapas">
            <button type="button" class="stepper-arrow" data-action="step-prev" aria-label="Etapa anterior">&#8592;</button>
            <button type="button" class="stepper-arrow" data-action="step-next" aria-label="Próxima etapa">&#8594;</button>
        </div>
    </div>
    <div class="stepper-tabs" role="tablist" aria-label="Etapas de uso">
        {dots_html}
    </div>
    <div class="stepper-stage" aria-live="polite">
        {slides_html}
    </div>
    <div class="stepper-progress-track" aria-hidden="true">
        <div class="stepper-progress-fill" style="width:{progress_pct}%;"></div>
    </div>
</section>

<section class="card landing-packages">
    <div class="card-title-row">
        <div>
            <h2>Nossos Pacotes</h2>
            <p class="text-muted" style="margin:0;">Escolha entre planos regionais ou cobertura global sem tarifas de roaming.</p>
        </div>
        <a href="#/cobertura" class="btn btn-outline">Simular roteiro de viagem</a>
    </div>
    <div class="packages-grid">
        {packages_html}
    </div>
</section>

<section class="card">
    <h2>Dúvidas rápidas</h2>
    <div class="faq-list">
        <details>
            <summary>O que é um eSIM e preciso trocar meu chip?</summary>
            <p>O eSIM é um chip virtual já embutido nos celulares modernos. Você mantém seu número principal e usa a GlobalSIM apenas para dados no exterior.</p>
        </details>
        <details>
            <summary>Posso usar o mesmo pacote em vários países?</summary>
            <p>Sim. Os planos Europa e América cobrem múltiplos países da respectiva região, e o pacote Global funciona em qualquer país atendido.</p>
        </details>
        <details>
            <summary>Como saber qual pacote escolher?</summary>
            <p>Acesse <a href="#/cobertura" class="link-action">Consulta &amp; Cobertura</a> e informe os códigos dos países da viagem para receber a recomendação automática.</p>
        </details>
    </div>
</section>

<section class="card credits-cta-card">
    <div>
        <h2>Sobre o Projeto &amp; Créditos</h2>
        <p class="text-muted" style="margin:0;">Conheça o briefing acadêmico de Estruturas de Dados II (UNEB) e os integrantes responsáveis pelo GlobalSIM.</p>
    </div>
    <a href="#/creditos" class="btn btn-primary">Ver Créditos</a>
</section>"##,
        countries_count = countries_count,
        clients_count = clients_count,
        pkg_len = packages.len(),
        dots_html = dots_html,
        slides_html = slides_html,
        progress_pct = progress_pct,
        packages_html = packages_html,
    )
}

pub fn render_credits() -> String {
    r##"<div class="credits-page">
    <section class="hero-banner credits-hero">
        <div class="credits-hero-copy">
            <h1>Créditos &amp; Briefing do Trabalho</h1>
            <p>Projeto prático da disciplina <strong>Estruturas de Dados II (ED2)</strong> — Sistemas de Informação (UNEB) · Profra. Maria Inés Restovic.</p>
            <div class="tech-stack-pills" aria-label="Tecnologias e bibliotecas utilizadas">
                <span class="tech-pill">Rust</span>
                <span class="tech-pill">WebAssembly (WASM)</span>
                <span class="tech-pill">wasm-bindgen</span>
                <span class="tech-pill">web-sys</span>
                <span class="tech-pill">Serde JSON</span>
                <span class="tech-pill">LocalStorage</span>
                <span class="tech-pill">Leaflet.js</span>
                <span class="tech-pill">HTML · CSS · SVG</span>
            </div>
        </div>
    </section>

    <section class="card">
        <h2>Briefing do Projeto</h2>
        <p class="text-muted">
            O <strong>GlobalSIM</strong> simula uma operadora internacional de eSIMs construída de forma incremental para aplicar,
            integrar e instrumentar as principais estruturas de dados da disciplina em uma aplicação Web real compilada para <strong>Rust + WebAssembly</strong>:
        </p>
        <div class="about-pillars">
            <div class="about-pillar">
                <strong>Etapa 1 · Tabela Hash</strong>
                <span>Gerenciamento dos países atendidos, consulta de cobertura por código ISO e análise de buckets e colisões.</span>
            </div>
            <div class="about-pillar">
                <strong>Etapa 2 · Árvore B</strong>
                <span>Indexação de clientes e eSIMs em grande volume (1.000+ registros), com persistência e integração com países.</span>
            </div>
            <div class="about-pillar">
                <strong>Etapa 3 · Grafos</strong>
                <span>Rede internacional ponderada por latência (ms) com BFS, DFS, Dijkstra e consulta integrada das 3 estruturas.</span>
            </div>
        </div>
    </section>

    <div class="grid-2col">
        <article class="card profile-card">
            <img src="img/marcelolivros.jpg" alt="Foto de Marcelo Líryo" class="profile-avatar" width="160" height="160">
            <h2 class="profile-name">Marcelo Líryo</h2>
            <p class="profile-bio">Estudante de SI da UNEB</p>
            <div class="social-links" aria-label="Redes e repositórios de Marcelo Líryo">
                <a href="https://www.linkedin.com/in/marceloliryo/" target="_blank" rel="noopener noreferrer" class="social-link">
                    <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M19 3a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14m-.5 15.5v-5.3a3.26 3.26 0 0 0-3.26-3.26c-.85 0-1.84.52-2.28 1.3v-1.11h-2.79v8.37h2.79v-4.93c0-.77.62-1.4 1.39-1.4a1.4 1.4 0 0 1 1.4 1.4v4.93h2.75M6.88 8.56a1.68 1.68 0 0 0 1.68-1.68c0-.93-.75-1.69-1.68-1.69a1.69 1.69 0 0 0-1.69 1.69c0 .93.76 1.68 1.69 1.68m1.39 9.94v-8.37H5.5v8.37h2.77z"/></svg>
                    <span>LinkedIn</span>
                </a>
                <a href="https://github.com/MarceloLiryo/GlobalSIM-ED2" target="_blank" rel="noopener noreferrer" class="social-link">
                    <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 2A10 10 0 0 0 2 12c0 4.42 2.87 8.17 6.84 9.5.5.08.66-.23.66-.5v-1.69c-2.77.6-3.36-1.34-3.36-1.34-.46-1.16-1.11-1.47-1.11-1.47-.91-.62.07-.6.07-.6 1 .07 1.53 1.03 1.53 1.03.87 1.52 2.34 1.07 2.91.83.09-.65.35-1.09.63-1.34-2.22-.25-4.55-1.11-4.55-4.92 0-1.11.38-2 1.03-2.71-.1-.25-.45-1.29.1-2.64 0 0 .84-.27 2.75 1.02.79-.22 1.65-.33 2.5-.33.85 0 1.71.11 2.5.33 1.91-1.29 2.75-1.02 2.75-1.02.55 1.35.2 2.39.1 2.64.65.71 1.03 1.6 1.03 2.71 0 3.82-2.34 4.66-4.57 4.91.36.31.69.92.69 1.85V21c0 .27.16.59.67.5C19.14 20.16 22 16.42 22 12A10 10 0 0 0 12 2z"/></svg>
                    <span>GitHub</span>
                </a>
                <a href="https://gitlab.com/4lgu3m" target="_blank" rel="noopener noreferrer" class="social-link">
                    <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="m22.65 14.39-1.27-3.92L18.87 2.8a.63.63 0 0 0-1.19 0l-2.51 7.67H8.83L6.32 2.8a.63.63 0 0 0-1.19 0L2.62 10.47l-1.27 3.92a1.26 1.26 0 0 0 .46 1.41L12 23.2l10.19-7.4a1.26 1.26 0 0 0 .46-1.41z"/></svg>
                    <span>GitLab</span>
                </a>
            </div>
        </article>

        <article class="card profile-card">
            <img src="img/avatar-janderson.svg" alt="Foto de Janderson Blanki" class="profile-avatar" width="160" height="160">
            <h2 class="profile-name">Janderson Blanki</h2>
            <p class="profile-bio">Estudante de SI da UNEB</p>
            <div class="social-links" aria-label="Redes e repositórios de Janderson Blanki">
                <a href="https://github.com/blanskijanderson-coder" target="_blank" rel="noopener noreferrer" class="social-link">
                    <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 2A10 10 0 0 0 2 12c0 4.42 2.87 8.17 6.84 9.5.5.08.66-.23.66-.5v-1.69c-2.77.6-3.36-1.34-3.36-1.34-.46-1.16-1.11-1.47-1.11-1.47-.91-.62.07-.6.07-.6 1 .07 1.53 1.03 1.53 1.03.87 1.52 2.34 1.07 2.91.83.09-.65.35-1.09.63-1.34-2.22-.25-4.55-1.11-4.55-4.92 0-1.11.38-2 1.03-2.71-.1-.25-.45-1.29.1-2.64 0 0 .84-.27 2.75 1.02.79-.22 1.65-.33 2.5-.33.85 0 1.71.11 2.5.33 1.91-1.29 2.75-1.02 2.75-1.02.55 1.35.2 2.39.1 2.64.65.71 1.03 1.6 1.03 2.71 0 3.82-2.34 4.66-4.57 4.91.36.31.69.92.69 1.85V21c0 .27.16.59.67.5C19.14 20.16 22 16.42 22 12A10 10 0 0 0 12 2z"/></svg>
                    <span>GitHub</span>
                </a>
            </div>
        </article>
    </div>
</div>"##.to_string()
}
