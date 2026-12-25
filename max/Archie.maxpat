{
  "patcher": {
    "fileversion": 1,
    "classnamespace": "box",
    "rect": [60, 60, 780, 380],
    "openrect": [0, 0, 220, 169],
    "openinpresentation": 1,
    "devicewidth": 220,
    "latency": 0,
    "autosave": 0,
    "boxes": [
      {"box": {"id": "input", "maxclass": "newobj", "text": "plugin~", "patching_rect": [30, 30, 100, 22]}},
      {"box": {"id": "output", "maxclass": "newobj", "text": "plugout~", "patching_rect": [30, 240, 100, 22]}},
      {"box": {"id": "write", "maxclass": "newobj", "text": "sfrecord~ 2", "patching_rect": [200, 240, 100, 22]}},
      {"box": {"id": "load", "maxclass": "newobj", "text": "live.thisdevice", "patching_rect": [200, 30, 100, 22]}},
      {"box": {"id": "control", "maxclass": "newobj", "text": "js capture.js", "patching_rect": [200, 90, 480, 22]}},
      {"box": {"id": "title", "maxclass": "comment", "text": "ARCHIE   /   CAPTURE", "fontface": 1, "fontsize": 14, "textcolor": [0.30, 0.85, 0.72, 1], "patching_rect": [340, 150, 190, 24], "presentation": 1, "presentation_rect": [12, 10, 196, 24]}},
      {"box": {"id": "left", "maxclass": "meter~", "patching_rect": [30, 130, 60, 10], "presentation": 1, "presentation_rect": [14, 48, 192, 12]}},
      {"box": {"id": "right", "maxclass": "meter~", "patching_rect": [115, 130, 60, 10], "presentation": 1, "presentation_rect": [14, 65, 192, 12]}},
      {"box": {"id": "state", "maxclass": "live.comment", "text": "Starting…", "patching_rect": [340, 190, 190, 24], "presentation": 1, "presentation_rect": [12, 91, 196, 22]}},
      {"box": {"id": "info", "maxclass": "live.comment", "text": "STEREO   •   PRE-MIXER", "patching_rect": [340, 230, 190, 22], "presentation": 1, "presentation_rect": [12, 128, 196, 20]}}
    ],
    "lines": [
      {"patchline": {"source": ["input", 0], "destination": ["output", 0]}},
      {"patchline": {"source": ["input", 1], "destination": ["output", 1]}},
      {"patchline": {"source": ["input", 0], "destination": ["write", 0]}},
      {"patchline": {"source": ["input", 1], "destination": ["write", 1]}},
      {"patchline": {"source": ["input", 0], "destination": ["left", 0]}},
      {"patchline": {"source": ["input", 1], "destination": ["right", 0]}},
      {"patchline": {"source": ["load", 0], "destination": ["control", 0]}},
      {"patchline": {"source": ["control", 0], "destination": ["write", 0]}},
      {"patchline": {"source": ["control", 1], "destination": ["state", 0]}}
    ]
  }
}
