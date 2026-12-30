# Smooth's icon in purple: every colour of the old one is a mix of four, and each of the four gets its new colour.
from pathlib import Path
import numpy as np
from PIL import Image
HERE = Path(__file__).parent
ICON = HERE.parents[1] / "Smooth Bocchita Edition/source/crates/shell/res/smooth.ico"
OLD = HERE / "work/smooth-old.ico"
OLD.parent.mkdir(exist_ok=True)
if not OLD.exists():
    OLD.write_bytes(ICON.read_bytes())
BEFORE = np.array([(36, 22, 70), (238, 112, 88), (255, 247, 240), (0, 0, 0)], float)
AFTER = np.array([(40, 30, 66), (167, 139, 250), (255, 255, 255), (0, 0, 0)], float)
mix = np.linalg.inv(np.hstack([BEFORE, np.ones((4, 1))]).T)
ico = Image.open(OLD)
sizes, frames = sorted(ico.info["sizes"]), []
for size in sizes:
    ico.size = size
    a = np.array(ico.convert("RGBA")).astype(float)
    parts = np.clip(np.dstack([a[:, :, :3], np.ones(a.shape[:2])]) @ mix.T, 0, 1)
    parts /= np.maximum(parts.sum(2, keepdims=True), 1e-6)
    a[:, :, :3] = np.clip(parts @ AFTER, 0, 255)
    frames.append(Image.fromarray(a.round().astype(np.uint8), "RGBA"))
frames[-1].save(ICON, sizes=sizes, append_images=frames[:-1])
frames[-1].save(HERE / "work/smooth-icon.png")
