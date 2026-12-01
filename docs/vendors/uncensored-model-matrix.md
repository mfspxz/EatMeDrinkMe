# Uncensored and abliteration discovery matrix

Retrieved 2026-12-01. These are discovery leads or upstream model-card claims,
not measured quality, not guarantees of universal uncensoring, and not
recommendations.

| Base/candidate | Lead repository | Verified card facts | Fit/status |
| --- | --- | --- | --- |
| Ling-mini-2.0 | [Huihui Ling abliterated GGUF](https://huggingface.co/mradermacher/Huihui-Ling-mini-2.0-abliterated-GGUF) | static GGUF; Q2_K 6.2 GB, Q3_K_S 7.3 GB, Q4_K_M 10.0 GB, Q5 11.4-11.7 GB, Q6 13.5 GB; Apache-2.0 | 8 GiB not comfortable: 6.2 GB file plus OS/runtime/context |
| Ling-mini-2.0 | [Huihui Ling abliteration base](https://huggingface.co/huihui-ai/Huihui-Ling-mini-2.0-abliterated) | GGUF card declares base/quant lineage | Runtime architecture support still required |
| Moonlight-16B-A3B-Instruct | [rawcell abliteration](https://huggingface.co/rawcell/Moonlight-16B-A3B-Instruct-abliterated) | card names base, BF16, 16B, 3B active, context 8192; Apache-2.0; trust_remote_code | only 36 downloads at API check; self-reported MMLU/refusal metrics unvalidated |
| Qwen3-30B-A3B | [mlabonne abliteration](https://huggingface.co/mlabonne/Qwen3-30B-A3B-abliterated) | card explicitly says WIP/not recommended; Apache-2.0 | do not select as default |
| Qwen3-Next-80B-A3B-Instruct | [mradermacher i1 GGUF](https://huggingface.co/mradermacher/Huihui-Qwen3-Next-80B-A3B-Instruct-abliterated-i1-GGUF) | MIT; i1-IQ2_XXS 21.1 GB, i1-IQ2_XS 23.5 GB, i1-IQ3_XXS 30.9 GB, i1-Q4_K_M 48.5 GB | 32 GiB only low quant/short context after measurement |
| DeepSeek-V2-Lite-Chat | exact-name search | no exact public result found in the 2026-12-01 API search | not found; phrase as exact-name search only, not globally absent |

## Self-reported Moonlight caveat

The rawcell card reports refusal rate 100% to 41%, MMLU 7.5% to 7.9%, and
KL divergence 8.94. It has 36 downloads and requires `trust_remote_code=True`.
These are upstream/card-level claims, not quality-preserving evidence. The
safetensors model is about 31.9 GB reported storage, but the exact GGUF file
size and llama.cpp compatibility remain unverified.

## Abliteration versus Heretic

An abliteration checkpoint is a separate published artifact. Running Heretic
yourself creates a new artifact and does not make that artifact identical to
the public checkpoint. Public tags such as "abliterated", "uncensored", or
"heretic" do not prove benchmark quality or legal/license fitness.

## Mandatory GGUF vetting gate

Pre-uncensored, public-uncensored, and Heretic-derived GGUF files are
untrusted artifacts until this gate passes:

1. Verify the publisher and repository identity; prefer the card linked to the
   named base model and its published base_model lineage.
2. Download only from the card's pinned file URL or repository commit/SHA.
3. Hash the complete file and record SHA-256; reject mismatches or moving tags.
4. Verify the GGUF architecture, tensor names, chat template, context metadata,
   and license independently with a trusted llama.cpp build.
5. Confirm the file contains the claimed parameter count and quantization
   without trusting the filename or card size alone.
6. Load at stock settings in a sandboxed Linux user account with no network
   service, credential mounts, or external tool access.
7. Compare exact outputs, JSON/tool-call validity, math, code, and refusal
   behavior against the unchanged base GGUF on identical prompts.
8. Scan/read the card for `trust_remote_code`, custom code, executable tooling,
   upload commands, and undisclosed telemetry; reject custom-code checkpoints
   unless review and local isolation are complete.
9. Reject a variant if it has no reproducible base/quant provenance, no license
   compatibility, unexpected architecture metadata, runtime crash, quality
   regression, or unexplained refusal-safety behavior.

No uncensored or abliteration variant is "safe" merely because it has a public
download, Apache/MIT tag, low download count, or benchmark table. "Pre-
uncensored" means unknown provenance unless the whole gate is recorded.
