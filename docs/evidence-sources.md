# Evidence source index

Retrieved 2026-12-01 unless a source states otherwise.

## Hardware and OS

- Lenovo PSREF: <https://psref.lenovo.com/Detail/ThinkPad/ThinkPad_E14_Gen_2_Intel?M=20TA004NUS>
- Lenovo PSREF PDF:
  <https://psref.lenovo.com/syspool/Sys/PDF/ThinkPad/ThinkPad_E14_Gen_2_Intel/ThinkPad_E14_Gen_2_Intel_Spec.pdf>
- Pop!_OS installation: <https://system76.com/support/install-pop/>

## Models

- Moonlight: <https://huggingface.co/moonshotai/Moonlight-16B-A3B-Instruct>
- Qwen3-30B-A3B: <https://huggingface.co/Qwen/Qwen3-30B-A3B>
- Qwen3-Next: <https://huggingface.co/Qwen/Qwen3-Next-80B-A3B-Instruct>
- Ling-mini-2.0: <https://huggingface.co/inclusionAI/Ling-mini-2.0>

## Runtime and Heretic

- llama.cpp repository: <https://github.com/ggml-org/llama.cpp>
- llama.cpp build docs: <https://github.com/ggml-org/llama.cpp/blob/master/docs/build.md>
- Inspected llama.cpp revision:
  `e5cd6e34ba1070a3e39c49d2388d7f188ef4fe35`
- Source checks confirmed architecture implementations for `bailingmoe2`
  (Ling-style), `deepseek2` (Moonlight-style), and `qwen3next`; native MTP
  graph code exists for DeepSeek2 and Qwen3Next. Candidate GGUF tensor names,
  chat templates, and MTP weight presence still require a load test.
- canonical Heretic: <https://github.com/p-e-w/heretic>
- pinned submodule revision: `cd315cbceb0232755a1e4402ac42a5ffb10398e1`

## REAP/PEER

No primary REAP or PEER paper/code evidence was locally verified during this
pass. The existing REAP/PEER design remains a hypothesis and must not be
promoted to implementation or throughput claims until primary sources and
same-machine benchmarks are attached.
