"""Persistência da topologia da rede internacional (Grafo)."""
import json
from pathlib import Path
from typing import Any


class NetworkRepository:
    """Responsável exclusivamente pela leitura e gravação de app/data/network.json."""

    def __init__(self, filepath: str | Path | None = None) -> None:
        if filepath is None:
            base_dir = Path(__file__).resolve().parent.parent
            self.filepath = base_dir / "data" / "network.json"
        else:
            self.filepath = Path(filepath)

    def load(self) -> dict[str, Any]:
        if not self.filepath.exists():
            return {"vertices": [], "edges": []}

        data = json.loads(self.filepath.read_text(encoding="utf-8"))
        if not isinstance(data, dict):
            raise ValueError("O arquivo da rede deve conter um objeto JSON.")

        vertices = data.get("vertices", [])
        edges = data.get("edges", [])
        if not isinstance(vertices, list) or not isinstance(edges, list):
            raise ValueError("Os campos 'vertices' e 'edges' da rede devem ser listas.")

        return {"vertices": vertices, "edges": edges}

    def save(self, data: dict[str, Any]) -> None:
        self.filepath.parent.mkdir(parents=True, exist_ok=True)
        temporary = self.filepath.with_suffix(self.filepath.suffix + ".tmp")
        temporary.write_text(
            json.dumps(data, ensure_ascii=False, indent=2) + "\n",
            encoding="utf-8",
        )
        temporary.replace(self.filepath)
