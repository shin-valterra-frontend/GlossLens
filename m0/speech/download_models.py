"""Downloads the models the owner approved on 23/12/2026. Resumes if interrupted."""
import sys, time
from huggingface_hub import snapshot_download
M = {"whisper": ("deepdml/faster-whisper-large-v3-turbo-ct2", None), "qwen06": ("Qwen/Qwen3-ASR-0.6B-hf", None),
     "qwen17": ("Qwen/Qwen3-ASR-1.7B-hf", None), "vieneu": ("pnnbao-ump/VieNeu-TTS-v3-Turbo", ["onnx_int8/*", "config.json", "denoiser.onnx"])}
r, p = M[sys.argv[1]]; t = time.time()
print(sys.argv[1], snapshot_download(r, allow_patterns=p, max_workers=4), f"{time.time()-t:.0f}s", flush=True)
