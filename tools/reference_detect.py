"""Эталон: детекции оригинальной библиотеки rfdetr (PyTorch) для сверки с Rust.

Запуск:
    C:\\Users\\warma\\venvs\\aisana\\Scripts\\python.exe tools\\reference_detect.py фото.png
"""
import sys
from pathlib import Path

from PIL import Image
from rfdetr import RFDETRSmall

ROOT = Path(__file__).resolve().parent.parent
img = Image.open(sys.argv[1]).convert("RGB")
w, h = img.size

model = RFDETRSmall(pretrain_weights=str(ROOT / "models" / "weights.pt"))
det = model.predict(img, threshold=0.0)

order = det.confidence.argsort()[::-1][:10]
for i in order:
    x0, y0, x1, y1 = det.xyxy[i]
    print(f"{det.class_id[i]} {det.confidence[i]:.4f} {x0 / w:.4f} {y0 / h:.4f} {x1 / w:.4f} {y1 / h:.4f}")
