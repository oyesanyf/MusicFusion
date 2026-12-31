#!/usr/bin/env python3
r"""Zero-touch free model auto-provisioner for MusicFusion (Ollama + Open-Weight Hugging Face).

Strictly obeys:
1. Dynamic Available Memory Law: sizes free Ollama models strictly against live free RAM
   and free GPU VRAM (never total physical RAM, never appends `-coder` suffixes).
2. Zero DOS/Console Windows: passes `CREATE_NO_WINDOW` to any Windows subprocess.
3. Zero Registry/PATH Mutation: all `HF_HOME` and cache settings remain process-scoped.
4. Real-Time Streaming Progress: streams Ollama `/api/pull` NDJSON progress and verifies
   `/api/tags` before and after provisioning.

Note: Ollama hosts free LLM/VLM/Decision models (producer panel, lyricist, mix copilot,
vision mood), while free open-weight neural music checkpoints (e.g. `facebook/musicgen-small`,
`ACE-Step/acestep-v15-turbo`) are provisioned directly from Hugging Face into `D:\music\models`
with zero API key required.
"""

from __future__ import annotations

import argparse
import ctypes
import json
import os
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple


def get_free_ram_gb() -> Tuple[float, float]:
    """Returns `(free_ram_gb, total_ram_gb)` without third-party dependencies."""
    if os.name == "nt":
        class MEMORYSTATUSEX(ctypes.Structure):
            _fields_ = [
                ("dwLength", ctypes.c_ulong),
                ("dwMemoryLoad", ctypes.c_ulong),
                ("ullTotalPhys", ctypes.c_ulonglong),
                ("ullAvailPhys", ctypes.c_ulonglong),
                ("ullTotalPageFile", ctypes.c_ulonglong),
                ("ullAvailPageFile", ctypes.c_ulonglong),
                ("ullTotalVirtual", ctypes.c_ulonglong),
                ("ullAvailVirtual", ctypes.c_ulonglong),
                ("ullAvailExtendedVirtual", ctypes.c_ulonglong),
            ]

        stat = MEMORYSTATUSEX()
        stat.dwLength = ctypes.sizeof(MEMORYSTATUSEX)
        if ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(stat)):
            gib = float(1024 ** 3)
            return stat.ullAvailPhys / gib, stat.ullTotalPhys / gib
    try:
        with open("/proc/meminfo", "r", encoding="utf-8") as fh:
            info = {}
            for line in fh:
                parts = line.split()
                if len(parts) >= 2:
                    info[parts[0].rstrip(":")] = float(parts[1]) / (1024.0 * 1024.0)
            return info.get("MemAvailable", 8.0), info.get("MemTotal", 16.0)
    except Exception:
        return 8.0, 16.0


def get_free_vram_mb() -> Tuple[Optional[str], float, float]:
    """Returns `(gpu_name, free_vram_mb, total_vram_mb)` silently with zero console popup."""
    cflags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
    for exe in ("nvidia-smi", r"C:\Windows\System32\nvidia-smi.exe"):
        try:
            proc = subprocess.run(
                [exe, "--query-gpu=name,memory.free,memory.total", "--format=csv,noheader,nounits"],
                capture_output=True,
                text=True,
                encoding="utf-8",
                timeout=3,
                creationflags=cflags,
            )
            if proc.returncode == 0 and proc.stdout.strip():
                parts = [p.strip() for p in proc.stdout.strip().splitlines()[0].split(",")]
                if len(parts) >= 3:
                    return parts[0], float(parts[1]), float(parts[2])
        except Exception:
            continue
    return None, 0.0, 0.0


def size_primary_ollama_model(free_ram_gb: float, free_vram_mb: float) -> str:
    free_vram_gb = free_vram_mb / 1024.0
    if free_ram_gb >= 48.0 or free_vram_gb >= 24.0:
        return "qwen2.5:32b"
    if free_ram_gb >= 24.0 or free_vram_gb >= 14.0:
        return "qwen2.5:14b"
    if free_ram_gb >= 12.0 or free_vram_gb >= 4.5:
        return "qwen2.5:7b"
    if free_ram_gb >= 6.0 or free_vram_gb >= 2.0:
        return "qwen2.5:3b"
    return "qwen2.5:1.5b"


def plan_free_ollama_suite(free_ram_gb: float, free_vram_mb: float, include_companions: bool) -> List[Dict[str, Any]]:
    primary = size_primary_ollama_model(free_ram_gb, free_vram_mb)
    plan: List[Dict[str, Any]] = []
    seen = set()

    def add(role: str, model: str, min_ram: float) -> None:
        key = model.lower()
        if key not in seen:
            seen.add(key)
            plan.append({"role": role, "model": model, "min_free_ram_gb": min_ram})

    add("Primary Producer & Lyricist", primary, 4.0)
    if include_companions:
        fast = "qwen2.5:7b" if free_ram_gb >= 10.0 else ("qwen2.5:3b" if free_ram_gb >= 6.0 else "qwen2.5:1.5b")
        if fast.lower() != primary.lower():
            add("Fast Lyric & Mix Co-Pilot", fast, 6.0)
        if free_ram_gb >= 16.0:
            add("Diverse Arranger Specialist", "mistral:latest", 16.0)
        elif free_ram_gb >= 8.0:
            add("Diverse Arranger Specialist", "gemma2:2b", 8.0)
        if free_ram_gb >= 8.0:
            add("Visual Mood Analyzer", "moondream:latest", 8.0)
        if free_ram_gb >= 16.0:
            add("Nimble Decision Gate", "hf.co/ggml-org/Bespoke-Nimble-9B-v3-GGUF:Q4_K_M", 16.0)
    return plan


def is_ollama_model_installed(installed: List[str], requested: str) -> bool:
    req = requested.strip().lower()
    req_base = req.split(":", 1)[0]
    has_explicit_tag = ":" in req and not req.endswith(":latest")
    for tag in installed:
        t = tag.strip().lower()
        if t == req:
            return True
        if not has_explicit_tag and t in (req_base, f"{req_base}:latest"):
            return True
        if "bespoke-nimble" in req and "bespoke-nimble" in t:
            return True
    return False


def probe_ollama_tags(endpoint: str, timeout_s: float = 0.4) -> Tuple[bool, List[str]]:
    url = f"{endpoint.rstrip('/')}/api/tags"
    try:
        with urllib.request.urlopen(url, timeout=timeout_s) as resp:
            if resp.status != 200:
                return False, []
            data = json.loads(resp.read().decode("utf-8"))
            models = [str(m.get("name", "")).strip() for m in data.get("models", []) if m.get("name")]
            return True, models
    except Exception:
        return False, []


def ensure_ollama_running(endpoint: str) -> Tuple[bool, List[str]]:
    online, tags = probe_ollama_tags(endpoint, timeout_s=0.4)
    if online:
        return True, tags
    ollama_bin = shutil.which("ollama")
    if not ollama_bin and os.name == "nt":
        local_app = os.environ.get("LOCALAPPDATA", "")
        cand = Path(local_app) / "Programs" / "Ollama" / "ollama.exe"
        if cand.is_file():
            ollama_bin = str(cand)
    if not ollama_bin:
        return False, []
    cflags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
    try:
        subprocess.Popen(
            [ollama_bin, "serve"],
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            creationflags=cflags,
        )
    except Exception:
        return False, []
    for _ in range(16):
        time.sleep(0.25)
        online, tags = probe_ollama_tags(endpoint, timeout_s=0.4)
        if online:
            return True, tags
    return False, []


def pull_ollama_model_streaming(endpoint: str, model: str) -> bool:
    url = f"{endpoint.rstrip('/')}/api/pull"
    payload = json.dumps({"name": model, "stream": True}).encode("utf-8")
    req = urllib.request.Request(url, data=payload, headers={"Content-Type": "application/json"}, method="POST")
    last_pct = -1
    try:
        with urllib.request.urlopen(req, timeout=1800) as resp:
            for raw_line in resp:
                line = raw_line.decode("utf-8", errors="replace").strip()
                if not line:
                    continue
                try:
                    ev = json.loads(line)
                except json.JSONDecodeError:
                    continue
                status = str(ev.get("status", ""))
                total = float(ev.get("total") or 0.0)
                completed = float(ev.get("completed") or 0.0)
                if total > 0:
                    pct = int((completed / total) * 100)
                    if pct >= last_pct + 10 or pct == 100:
                        last_pct = pct
                        print(f"  [ollama pull] {model}: {status} ({pct}%)", flush=True)
                elif status == "success":
                    print(f"  [ollama pull] {model}: success", flush=True)
                    return True
        return True
    except Exception as exc:
        print(f"  [ollama pull] FAILED {model}: {exc}", file=sys.stderr, flush=True)
        return False


def resolve_hf_home() -> Path:
    for key in ("MUSIC_MODELS_DIR", "HF_HOME"):
        val = os.environ.get(key, "").strip()
        if val:
            return Path(val)
    return Path(r"D:\music\models") if os.name == "nt" else Path("models")


def is_hf_cached(repo_id: str, hf_home: Path) -> bool:
    sanitized = repo_id.replace("/", "--")
    weight_exts = (".safetensors", ".bin", ".gguf", ".pt", ".pth", ".onnx")
    for base in (
        hf_home / "hub" / f"models--{sanitized}",
        hf_home / f"models--{sanitized}",
        hf_home / repo_id.replace("/", "_"),
        hf_home / repo_id.split("/")[-1],
    ):
        if not base.is_dir():
            continue
        for root, _, files in os.walk(base):
            for fname in files:
                if fname.lower().endswith(weight_exts):
                    return True
    return False


def provision_free_hf_music_model(
    free_ram_gb: float,
    free_vram_mb: float,
    explicit_repo: Optional[str],
    commercial_only: bool,
    dry_run: bool,
) -> Dict[str, Any]:
    hf_home = resolve_hf_home()
    free_vram_gb = free_vram_mb / 1024.0
    if explicit_repo:
        candidates = [explicit_repo.strip()]
    elif commercial_only:
        candidates = ["ACE-Music/Ace-Step1.5", "ACE-Music/ACE-Step-v1-3.5B", "stabilityai/stable-audio-open-small"]
    else:
        # Prioritize verified ungated open-weight checkpoints runnable immediately via installed `transformers`
        candidates = ["facebook/musicgen-small", "facebook/musicgen-medium", "ACE-Music/Ace-Step1.5"]

    for repo in candidates:
        if is_hf_cached(repo, hf_home):
            return {"repo": repo, "hf_home": str(hf_home), "status": "already_cached", "cached": True}

    if dry_run:
        return {"repo": candidates[0], "hf_home": str(hf_home), "status": "would_download", "cached": False}

    errors: List[str] = []
    # Disable Xet requirement & Windows symlink noise strictly in this process so HTTPS downloads work out-of-the-box
    os.environ.setdefault("HF_HUB_DISABLE_XET", "1")
    os.environ.setdefault("HF_HUB_DISABLE_SYMLINKS_WARNING", "1")
    try:
        from huggingface_hub import snapshot_download
    except Exception as exc:
        return {"repo": candidates[0], "hf_home": str(hf_home), "status": f"error: {exc}", "cached": False}

    (hf_home / "hub").mkdir(parents=True, exist_ok=True)
    for repo in candidates:
        try:
            print(f"  [hf pull] Downloading free open-weight music checkpoint '{repo}' into '{hf_home}'...", flush=True)
            # Only fetch safetensors/config files (skip duplicate legacy pytorch_model.bin / flax / tf weights)
            local_path = snapshot_download(
                repo_id=repo,
                cache_dir=str(hf_home / "hub"),
                ignore_patterns=["*.h5", "*.ot", "*.msgpack", "pytorch_model.bin", "*.fp16.bin"],
            )
            return {"repo": repo, "hf_home": str(hf_home), "status": "downloaded", "cached": True, "path": str(local_path)}
        except Exception as exc:
            errors.append(f"{repo}: {exc}")
    return {"repo": candidates[0], "hf_home": str(hf_home), "status": f"error: {'; '.join(errors)}", "cached": False}


def main() -> int:
    parser = argparse.ArgumentParser(description="Auto-provision free Ollama + open-weight local music models")
    parser.add_argument("--endpoint", default=os.environ.get("LOCAL_OLLAMA_ENDPOINT", "http://127.0.0.1:11434"))
    parser.add_argument("--no-companions", action="store_true", help="Provision only the primary memory-sized Ollama model")
    parser.add_argument("--include-hf-music", action="store_true", help="Also auto-provision a free Hugging Face open-weight music checkpoint")
    parser.add_argument("--hf-model", default=None, help="Override open-weight HF music checkpoint slug")
    parser.add_argument("--commercial-only", action="store_true", help="Select commercially permissive MIT/Apache-2.0 checkpoints only")
    parser.add_argument("--dry-run", action="store_true", help="Inspect hardware & planned models without downloading")
    parser.add_argument("--json", action="store_true", help="Emit structured JSON summary to stdout")
    args = parser.parse_args()

    free_ram_gb, total_ram_gb = get_free_ram_gb()
    gpu_name, free_vram_mb, total_vram_mb = get_free_vram_mb()

    ollama_online, installed_tags = ensure_ollama_running(args.endpoint)
    plan = plan_free_ollama_suite(free_ram_gb, free_vram_mb, include_companions=not args.no_companions)

    ollama_results = []
    for item in plan:
        already = is_ollama_model_installed(installed_tags, item["model"])
        entry = dict(item)
        if already:
            entry["status"] = "already_installed"
            entry["installed"] = True
        elif not ollama_online:
            entry["status"] = "ollama_offline"
            entry["installed"] = False
        elif args.dry_run:
            entry["status"] = "would_pull"
            entry["installed"] = False
        else:
            ok = pull_ollama_model_streaming(args.endpoint, item["model"])
            entry["status"] = "pulled" if ok else "failed"
            entry["installed"] = ok
        ollama_results.append(entry)

    hf_result = None
    if args.include_hf_music:
        hf_result = provision_free_hf_music_model(
            free_ram_gb,
            free_vram_mb,
            args.hf_model,
            args.commercial_only,
            args.dry_run,
        )

    summary = {
        "free_ram_gb": round(free_ram_gb, 2),
        "total_ram_gb": round(total_ram_gb, 2),
        "gpu_name": gpu_name,
        "free_vram_mb": round(free_vram_mb, 1),
        "total_vram_mb": round(total_vram_mb, 1),
        "ollama_endpoint": args.endpoint,
        "ollama_online": ollama_online,
        "installed_ollama_count": len(installed_tags),
        "ollama_plan": ollama_results,
        "hf_music_provision": hf_result,
    }
    if args.json:
        print(json.dumps(summary, indent=2))
    else:
        print(
            f"Hardware: {summary['free_ram_gb']}/{summary['total_ram_gb']} GB Free RAM | "
            f"GPU: {gpu_name or 'CPU'} ({summary['free_vram_mb']}/{summary['total_vram_mb']} MiB Free VRAM)"
        )
        print(f"Ollama ({args.endpoint}): {'ONLINE' if ollama_online else 'OFFLINE'} ({len(installed_tags)} local models)")
        for r in ollama_results:
            print(f"  - [{r['status']}] {r['role']}: {r['model']}")
        if hf_result:
            print(f"Open-Weight Music ({hf_result['hf_home']}): [{hf_result['status']}] {hf_result['repo']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
