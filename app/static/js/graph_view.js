(function () {
    const stage = document.getElementById("graph-canvas");
    const statusBox = document.getElementById("graph-node-status");
    const data = window.networkGraphData;
    if (!stage || !data || !Array.isArray(data.nodes)) return;

    const SVG_NS = "http://www.w3.org/2000/svg";
    const WIDTH = 860;
    const HEIGHT = 520;

    // Posições inspiradas no diagrama da Etapa 3 para os 8 países base.
    const PRESET_COORDS = {
        BR: { x: 270, y: 65 },
        US: { x: 590, y: 65 },
        PT: { x: 270, y: 205 },
        CA: { x: 590, y: 205 },
        ES: { x: 145, y: 340 },
        FR: { x: 375, y: 340 },
        JP: { x: 590, y: 340 },
        IT: { x: 375, y: 465 }
    };

    const nodes = data.nodes;
    const edges = Array.isArray(data.edges) ? data.edges : [];
    const highlightPath = Array.isArray(data.highlightPath) ? data.highlightPath : [];
    const highlightOrder = Array.isArray(data.highlightOrder) ? data.highlightOrder : [];
    const hubVertices = Array.isArray(data.hubVertices) ? data.hubVertices : [];

    const positions = {};
    const extraNodes = nodes.filter((n) => !PRESET_COORDS[n.code]);
    nodes.forEach((n) => {
        if (PRESET_COORDS[n.code]) {
            positions[n.code] = PRESET_COORDS[n.code];
        }
    });
    extraNodes.forEach((n, idx) => {
        const angle = (Math.PI * 2 * idx) / Math.max(1, extraNodes.length) - Math.PI / 4;
        positions[n.code] = {
            x: Math.round(WIDTH / 2 + 275 * Math.cos(angle)),
            y: Math.round(HEIGHT / 2 + 150 * Math.sin(angle))
        };
    });

    const highlightedEdges = new Set();
    for (let i = 0; i < highlightPath.length - 1; i += 1) {
        const pair = [highlightPath[i], highlightPath[i + 1]].sort().join("-");
        highlightedEdges.add(pair);
    }

    const activeNodeSet = new Set([...highlightPath, ...highlightOrder]);

    const svg = document.createElementNS(SVG_NS, "svg");
    svg.setAttribute("viewBox", `0 0 ${WIDTH} ${HEIGHT}`);
    svg.setAttribute("class", "graph-svg");
    svg.setAttribute("role", "img");
    svg.setAttribute("aria-label", "Diagrama interativo da rede internacional GlobalSIM");

    const edgeLayer = document.createElementNS(SVG_NS, "g");
    const labelLayer = document.createElementNS(SVG_NS, "g");
    const nodeLayer = document.createElementNS(SVG_NS, "g");

    edges.forEach((edge) => {
        const p1 = positions[edge.origin];
        const p2 = positions[edge.destination];
        if (!p1 || !p2) return;

        const key = [edge.origin, edge.destination].sort().join("-");
        const isHighlighted = highlightedEdges.has(key);

        const line = document.createElementNS(SVG_NS, "line");
        line.setAttribute("x1", String(p1.x));
        line.setAttribute("y1", String(p1.y));
        line.setAttribute("x2", String(p2.x));
        line.setAttribute("y2", String(p2.y));
        line.setAttribute("class", isHighlighted ? "graph-edge is-highlighted" : "graph-edge");
        edgeLayer.appendChild(line);

        const mx = (p1.x + p2.x) / 2;
        const my = (p1.y + p2.y) / 2;

        const badge = document.createElementNS(SVG_NS, "rect");
        badge.setAttribute("x", String(mx - 24));
        badge.setAttribute("y", String(my - 11));
        badge.setAttribute("width", "48");
        badge.setAttribute("height", "22");
        badge.setAttribute("rx", "11");
        badge.setAttribute("class", isHighlighted ? "graph-weight-bg is-highlighted" : "graph-weight-bg");
        labelLayer.appendChild(badge);

        const text = document.createElementNS(SVG_NS, "text");
        text.setAttribute("x", String(mx));
        text.setAttribute("y", String(my + 4));
        text.setAttribute("text-anchor", "middle");
        text.setAttribute("class", isHighlighted ? "graph-weight-text is-highlighted" : "graph-weight-text");
        text.textContent = `${edge.latency}ms`;
        labelLayer.appendChild(text);
    });

    function showNodeDetails(node) {
        if (!statusBox) return;
        const neighbors = edges
            .filter((e) => e.origin === node.code || e.destination === node.code)
            .map((e) => {
                const other = e.origin === node.code ? e.destination : e.origin;
                return `${other} (${e.latency} ms)`;
            });
        const connectionsText = neighbors.length > 0 ? neighbors.join(", ") : "Sem conexões ativas";
        statusBox.textContent = `${node.country} (${node.code}) · Região: ${node.region} · Grau: ${node.degree} · Conexões: ${connectionsText}`;
    }

    nodes.forEach((node) => {
        const pos = positions[node.code];
        if (!pos) return;

        const inPath = highlightPath.includes(node.code);
        const inVisited = activeNodeSet.has(node.code);
        const isHub = hubVertices.includes(node.code);

        const group = document.createElementNS(SVG_NS, "g");
        group.setAttribute("class", "graph-node-group");
        group.setAttribute("tabindex", "0");
        group.setAttribute("role", "button");
        group.setAttribute("aria-label", `${node.country} (${node.code}), grau ${node.degree}`);

        const circle = document.createElementNS(SVG_NS, "circle");
        circle.setAttribute("cx", String(pos.x));
        circle.setAttribute("cy", String(pos.y));
        circle.setAttribute("r", "26");

        let circleClass = "graph-node";
        if (inPath) circleClass += " is-path";
        else if (inVisited) circleClass += " is-visited";
        else if (isHub) circleClass += " is-hub";
        circle.setAttribute("class", circleClass);
        group.appendChild(circle);

        const codeText = document.createElementNS(SVG_NS, "text");
        codeText.setAttribute("x", String(pos.x));
        codeText.setAttribute("y", String(pos.y + 4));
        codeText.setAttribute("text-anchor", "middle");
        codeText.setAttribute("class", inPath || inVisited ? "graph-node-code is-active" : "graph-node-code");
        codeText.textContent = node.code;
        group.appendChild(codeText);

        const nameText = document.createElementNS(SVG_NS, "text");
        nameText.setAttribute("x", String(pos.x));
        nameText.setAttribute("y", String(pos.y + 42));
        nameText.setAttribute("text-anchor", "middle");
        nameText.setAttribute("class", "graph-node-label");
        nameText.textContent = node.country;
        group.appendChild(nameText);

        const orderIdx = highlightOrder.indexOf(node.code);
        if (orderIdx !== -1) {
            const stepBadge = document.createElementNS(SVG_NS, "circle");
            stepBadge.setAttribute("cx", String(pos.x + 21));
            stepBadge.setAttribute("cy", String(pos.y - 21));
            stepBadge.setAttribute("r", "10");
            stepBadge.setAttribute("class", "graph-step-badge");
            group.appendChild(stepBadge);

            const stepNum = document.createElementNS(SVG_NS, "text");
            stepNum.setAttribute("x", String(pos.x + 21));
            stepNum.setAttribute("y", String(pos.y - 17));
            stepNum.setAttribute("text-anchor", "middle");
            stepNum.setAttribute("class", "graph-step-text");
            stepNum.textContent = String(orderIdx + 1);
            group.appendChild(stepNum);
        }

        group.addEventListener("click", () => showNodeDetails(node));
        group.addEventListener("keydown", (event) => {
            if (event.key === "Enter" || event.key === " ") {
                event.preventDefault();
                showNodeDetails(node);
            }
        });

        nodeLayer.appendChild(group);
    });

    svg.appendChild(edgeLayer);
    svg.appendChild(labelLayer);
    svg.appendChild(nodeLayer);
    stage.replaceChildren(svg);

    const zoomOutBtn = document.getElementById("graph-zoom-out");
    const zoomResetBtn = document.getElementById("graph-zoom-reset");
    const zoomInBtn = document.getElementById("graph-zoom-in");
    let zoomLevel = 92;

    function applyZoom() {
        svg.style.width = `${zoomLevel}%`;
        if (zoomResetBtn) {
            zoomResetBtn.textContent = `${zoomLevel}%`;
        }
    }

    zoomOutBtn?.addEventListener("click", () => {
        zoomLevel = Math.max(60, zoomLevel - 15);
        applyZoom();
    });

    zoomInBtn?.addEventListener("click", () => {
        zoomLevel = Math.min(160, zoomLevel + 15);
        applyZoom();
    });

    zoomResetBtn?.addEventListener("click", () => {
        zoomLevel = 92;
        applyZoom();
    });

    applyZoom();
})();
