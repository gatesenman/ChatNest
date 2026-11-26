import { backend } from "./backend.ts";
import { iconSource } from "./brands.ts";
import type { Tile } from "./types.ts";

// Desktop toasts show the same icon as the sidebar. The shell already has every icon
// (bundled brand PNGs, cached favicons, letter tiles), so it renders each one to a PNG
// once and hands it to the host, which keeps it under toast-icons\<tile>.png.
const sent = new Map<string, string>();

export function syncToastIcons(tiles: Tile[]): void {
  for (const tile of tiles) {
    const src = iconSource(tile.icon, tile.catalogId) ?? "";
    const key = `${src.slice(0, 64)}|${src.length}|${tile.color}|${tile.name}|${tile.emoji ?? ""}`;
    if (sent.get(tile.id) === key) continue;
    sent.set(tile.id, key);
    void render(tile, src)
      .then((png) => (png ? backend.setToastIcon(tile.id, png) : undefined))
      .catch(() => sent.delete(tile.id));
  }
}

async function render(tile: Tile, src: string): Promise<string | null> {
  const size = 96;
  const canvas = document.createElement("canvas");
  canvas.width = size;
  canvas.height = size;
  const g = canvas.getContext("2d");
  if (!g) return null;
  if (src) {
    const image = new Image();
    image.src = src;
    await image.decode();
    g.drawImage(image, 0, 0, size, size);
  } else {
    g.fillStyle = tile.color || "#5c574e";
    g.beginPath();
    g.roundRect(0, 0, size, size, 22);
    g.fill();
    g.fillStyle = "#ffffff";
    g.font = "bold 50px 'Segoe UI', sans-serif";
    g.textAlign = "center";
    g.textBaseline = "middle";
    g.fillText(tile.emoji || (tile.name || "?").slice(0, 1).toUpperCase(), size / 2, size / 2 + 3);
  }
  return canvas.toDataURL("image/png");
}
