"""Downloads the speech and voice models from Hugging Face into models/hub. Stopping and starting again continues where it was."""
import os, sys
from huggingface_hub import snapshot_download
HUB = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "models", "hub")
# repository, fixed revision, files in use
for repo, rev, files in [
    ("deepdml/faster-whisper-large-v3-turbo-ct2", "4df90f75321148c3a29a9e2351b7ddf8f5b115a8", None),
    ("pnnbao-ump/VieNeu-TTS-v3-Turbo", "b5daee790bf7f94da74232259b4d8388dd2b80a7", ["*.json", "LICENSE", "NOTICE", "denoiser.onnx", "speaker_encoder.onnx", "onnx_int8/*", "onnx_update/*", "gguf/voices/*"]),
    ("OpenMOSS-Team/MOSS-Audio-Tokenizer-Nano-ONNX", "ceff0d0749bfb3fa2d61149794ec6feef0d1e1ae", None)]:
    print("  ", repo, flush=True)
    snapshot_download(repo, revision=rev, cache_dir=HUB, allow_patterns=files)
    d = os.path.join(HUB, "models--" + repo.replace("/", "--"), "refs"); os.makedirs(d, exist_ok=True)
    open(os.path.join(d, "main"), "w").write(rev)          # the app asks for "main" and works offline
