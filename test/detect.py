from ultralytics import YOLO

model = YOLO("yolo11n.onnx")

results = model.predict(
    source="test.jpg",
    conf=0.8,
    iou=0.45,
    save=True
)

for r in results:
    boxes = r.boxes
    for box in boxes:
        cls_id = int(box.cls[0])
        conf_score = float(box.conf[0])
        xyxy = box.xyxy[0].tolist()  # [x1, y1, x2, y2]
        print(f"class: {cls_id}, conf: {conf_score:.2f}, box: {xyxy}")
