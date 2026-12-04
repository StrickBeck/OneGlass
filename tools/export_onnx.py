"""Конвертация RF-DETR Small (weights.pt из Roboflow) в ONNX для приложения.

Запуск:
    C:\\Users\\warma\\venvs\\aisana\\Scripts\\python.exe tools\\export_onnx.py
"""
from pathlib import Path

import onnxruntime as ort
from rfdetr import RFDETRSmall

ROOT = Path(__file__).resolve().parent.parent
WEIGHTS = ROOT / "models" / "weights.pt"
OUT_DIR = ROOT / "models"

model = RFDETRSmall(pretrain_weights=str(WEIGHTS))
onnx_path = model.export(output_dir=str(OUT_DIR), verbose=False)
print("ONNX:", onnx_path)

sess = ort.InferenceSession(str(onnx_path), providers=["CPUExecutionProvider"])
for i in sess.get_inputs():
    print("input ", i.name, i.shape, i.type)
for o in sess.get_outputs():
    print("output", o.name, o.shape, o.type)
