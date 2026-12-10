---
title: Changelog
description: Release notes for claude-code-proxy.
---

## Unreleased

- Codex users can select GPT-6.1 Terra, including its `-fast` alias. Sonnet
  aliases now route to GPT-6.1 Terra instead of GPT-5.6 Terra.
- Codex routes Opus aliases to GPT-6.1 Sol instead of upstream's GPT-6 Sol
  routing.
- Codex routes Fable aliases to GPT-6 Astra through the full Responses API,
  instead of upstream's GPT-6 Sol routing.
- Kiro (AWS CodeWhisperer/Q) joins Codex, Kimi, Grok, OpenCode Go, and
  Cursor Agent as a supported provider. Sign in with an AWS IAM Identity
  Center or Builder ID account, or reuse an existing Kiro IDE or kiro-cli
  login. Serves real Claude Sonnet/Opus/Haiku tiers alongside DeepSeek,
  Kimi, MiniMax, GLM, and Qwen models, selectable via the `kiro:` prefix or
  as the configured `aliasProvider`.
  `claude-code-proxy kiro auth login/device/status/logout` manages
  credentials.
- Kiro serves Claude Opus 5.5 and Opus 5. With `aliasProvider` set to `kiro`,
  the `claude-opus-5-5` and `claude-opus-5` aliases resolve to those models.
  Kiro model discovery now works for IAM Identity Center subscriptions.
- This fork includes upstream v0.1.48 through v0.1.51. GPT-6.2 Astra and Sol
  are available by explicit model ID only; no alias or default routes to them.
  `gpt-6-astra` stays on the full Responses API.

## v0.1.51 (2026-12-04)

- Cursor subagents and Claude Code background requests, such as progress
  summaries, prompt suggestions and memory extraction, no longer evict each
  other's open runs or replace the main thread's stored conversation, so they
  keep continuing their conversations instead of writing the full context to
  the prompt cache again.
  ([#221](https://github.com/raine/claude-code-proxy/pull/221))
- OpenCode Go users can select `glm-5.4` and `minimax-m4`. GLM 5.3 models now
  accept `low` reasoning effort.
  ([#222](https://github.com/raine/claude-code-proxy/pull/222))

## v0.1.50 (2026-11-28)

- Cursor conversations now continue across Claude Code turns, so Cursor's
  prompt cache reuses earlier turns instead of writing the whole context again
  on every request. Set `CCP_CURSOR_CONTINUATION=off` to send the full
  transcript each time.
  ([#219](https://github.com/raine/claude-code-proxy/pull/219))
- Claude Code background requests on Codex, such as prompt suggestions, `/btw`
  side questions, away summaries and session renames, no longer take over the
  main conversation, so the next turn keeps its continuation instead of
  resending the full history or failing.
  ([#216](https://github.com/raine/claude-code-proxy/pull/216))
- Codex turns that end without output after a tool call no longer stall for
  minutes and fail with a 503 when Claude Code adds token-usage reminders after
  the tool result.
  ([#218](https://github.com/raine/claude-code-proxy/pull/218))

## v0.1.49 (2026-11-21)

- Codex users can select `gpt-6.2-astra` and `gpt-6.2-sol`, including their
  `-fast` variants, without a local model catalog.
  ([#215](https://github.com/raine/claude-code-proxy/pull/215))
- Codex compaction now works when a Claude Code hook or output style adds a
  system message after the user's compaction instruction.
  ([#204](https://github.com/raine/claude-code-proxy/issues/204),
  [#205](https://github.com/raine/claude-code-proxy/pull/205))
- Set `CCP_AUTO_REVIEW_EFFORT` or `autoReviewEffort` to change the Auto Mode
  classifier's reasoning effort without changing ordinary requests.
  ([#212](https://github.com/raine/claude-code-proxy/pull/212))
- Set `CCP_CODEX_REQUEST_COMPRESSION=1` to gzip outgoing Codex HTTP requests.
  Enabling compression selects HTTP unless you explicitly choose a transport.
  ([#202](https://github.com/raine/claude-code-proxy/pull/202))

## v0.1.48 (2026-11-01)

- Codex users can select GPT-6.1 Terra with `gpt-6.1-terra` or its
  `gpt-6.1-terra-fast` priority-tier variant.
  ([#197](https://github.com/raine/claude-code-proxy/pull/197))
- New API-supported models in the local Codex CLI catalog are recognized
  without waiting for a proxy release; account access is still required.
  ([#130](https://github.com/raine/claude-code-proxy/pull/130))
- Codex users can enable parallel tool calls on supported Sol, Terra, and Astra
  models with `CCP_CODEX_FULL_LANE=1`; the default remains unchanged.
  ([#36](https://github.com/raine/claude-code-proxy/issues/36),
  [#77](https://github.com/raine/claude-code-proxy/pull/77))
- Codex now falls back to HTTP automatically when eligible WebSocket setup
  failures occur before a request is sent, unless a transport is explicitly set.
  ([#172](https://github.com/raine/claude-code-proxy/issues/172),
  [#173](https://github.com/raine/claude-code-proxy/pull/173))
- Codex turns that finish without text after all tool calls succeed can end
  normally after one retry, instead of repeatedly retrying and failing.
  ([#122](https://github.com/raine/claude-code-proxy/pull/122))
- Codex usage reports include reasoning-token counts and subscription quota
  usage when supplied by the upstream service.
  ([#149](https://github.com/raine/claude-code-proxy/pull/149))
- OpenCode Go accepts its expanded model catalog, including DeepSeek V4.1 Flash,
  MiMo V2.6, GPT-6 Luna, Grok 4.7, and Claude Haiku 5.5. Use the `opencode-go/`
  prefix to select models shared with other providers.
  ([#188](https://github.com/raine/claude-code-proxy/pull/188))

## v0.1.47 (2026-10-25)

- Grok requests no longer fail with HTTP 502 because of the outdated default
  client version; version rejections now include instructions for updating it.
  ([#180](https://github.com/raine/claude-code-proxy/issues/180))
- Grok and Cursor browser login on Windows preserve the full login URL instead
  of truncating it at `&`.
  ([#106](https://github.com/raine/claude-code-proxy/issues/106),
  [#192](https://github.com/raine/claude-code-proxy/pull/192))
- Codex browser login keeps waiting for authentication after unrelated or
  malformed requests reach its callback listener.
  ([#167](https://github.com/raine/claude-code-proxy/pull/167))
- Unsupported message-thread continuations are rejected before reaching a
  provider, instead of silently treating partial history as a full conversation.
  ([#148](https://github.com/raine/claude-code-proxy/issues/148),
  [#191](https://github.com/raine/claude-code-proxy/pull/191))
- Codex empty-completion retries and the final 503 now appear in server logs,
  making these failures easier to diagnose without changing retry behavior.
  ([#177](https://github.com/raine/claude-code-proxy/issues/177),
  [#178](https://github.com/raine/claude-code-proxy/pull/178))

## v0.1.46 (2026-10-23)

- Cursor models can read and write files and run shell commands without stopping
  after one reply, displaying tool calls as text, or repeating completed calls.
  ([#166](https://github.com/raine/claude-code-proxy/issues/166),
  [#179](https://github.com/raine/claude-code-proxy/pull/179))
- Cursor models receive instructions for calling MCP and other client tools,
  including tools discovered through tool search.
  ([#179](https://github.com/raine/claude-code-proxy/pull/179))
- Cursor file reads no longer expose display line numbers that models could
  accidentally copy into files they write.
  ([#179](https://github.com/raine/claude-code-proxy/pull/179))
- Cursor context usage no longer appears inflated after tool calls.
  ([#179](https://github.com/raine/claude-code-proxy/pull/179))
- Cursor model effort variants, such as `cursor:claude-sonnet-5-5-medium`,
  now use the correct settings instead of failing with model-not-found errors.
  ([#193](https://github.com/raine/claude-code-proxy/pull/193))

## v0.1.45 (2026-10-10)

- Codex users can request the ultrafast service tier with
  `gpt-6-astra-ultrafast` or `gpt-6.1-sol-ultrafast`, or set
  `CCP_CODEX_SERVICE_TIER=ultrafast` for Messages requests.
  ([#170](https://github.com/raine/claude-code-proxy/pull/170))

## v0.1.44 (2026-10-07)

- Codex requests that repeatedly produce no output now fail after the proxy's
  retries, instead of Claude Code retrying them again and hanging for up to
  half an hour.
  ([#174](https://github.com/raine/claude-code-proxy/issues/174),
  [#175](https://github.com/raine/claude-code-proxy/pull/175))

## v0.1.43 (2026-09-30)

- Codex users can select GPT-6.1 Sol with `gpt-6.1-sol` or its
  `gpt-6.1-sol-fast` priority-tier variant.
  ([#169](https://github.com/raine/claude-code-proxy/issues/169))

## v0.1.42 (2026-09-23)

- Codex users can select GPT-6 Sol and GPT-6 Luna, including their `-fast`
  priority-tier variants.
  ([#165](https://github.com/raine/claude-code-proxy/pull/165))
- Codex now defaults to GPT-6 Sol. Opus and Fable aliases use GPT-6 Sol,
  Haiku aliases use GPT-6 Luna, and the Claude Opus 5.5 alias is supported.
  Sonnet remains on GPT-5.6 Terra.
  ([#165](https://github.com/raine/claude-code-proxy/pull/165))
- Grok users can select Grok 4.7 with `grok-4.7`.
  ([#162](https://github.com/raine/claude-code-proxy/pull/162))

## v0.1.41 (2026-09-19)

- Long Codex requests on the HTTP transport no longer hang for minutes and then
  fail: the proxy waits five minutes for the response headers instead of one,
  configurable with `CCP_CODEX_HEADER_TIMEOUT_MS` or `codex.headerTimeoutMs`,
  and a timeout there fails the request once rather than re-sending it.
  ([#160](https://github.com/raine/claude-code-proxy/pull/160))
- The installer correctly reports the existing version during upgrades instead
  of showing it as unknown.
  ([#157](https://github.com/raine/claude-code-proxy/issues/157))
- Codex requests use the current session header for cache affinity, improving
  compatibility with intermediaries that reject the legacy header.
  ([#156](https://github.com/raine/claude-code-proxy/pull/156))

## v0.1.40 (2026-09-14)

- Attach one or more monitor dashboards to a background proxy with
  `claude-code-proxy monitor`; dashboards reconnect automatically and detach
  without stopping the service.
  ([#134](https://github.com/raine/claude-code-proxy/pull/134))
- Monitor activity graphs remain accurate across machines with different clocks,
  and long-running proxies no longer accumulate unbounded monitor history.
  ([#134](https://github.com/raine/claude-code-proxy/pull/134))
- Exhausted Codex subscription limits now fail immediately instead of retrying
  for minutes, while preserving reset details for clients.
  ([#139](https://github.com/raine/claude-code-proxy/pull/139))
- HTTP connections honor the platform trust store, `SSL_CERT_FILE`, and
  `SSL_CERT_DIR`, enabling private certificate authorities and TLS-inspecting
  proxies. ([#143](https://github.com/raine/claude-code-proxy/pull/143))
- Codex compaction requests that omit a reasoning effort now use the configured
  compaction effort cap, reducing unnecessary latency and token usage.
  ([#151](https://github.com/raine/claude-code-proxy/pull/151))
- Image-heavy Claude Code sessions can send Anthropic-compatible requests up to
  64 MiB instead of becoming unusable after crossing the previous 16 MiB limit.
  ([#152](https://github.com/raine/claude-code-proxy/pull/152))
- Structured traffic captures redact replayable Codex compaction and reasoning
  data, reducing sensitive capture contents and file size.
  ([#153](https://github.com/raine/claude-code-proxy/pull/153))
- Grok streams show estimated input usage from the start and use the provider's
  exact total when available, so Claude Code's status bar no longer stays at
  zero input tokens. Grok 4.5 and 4.6 users can also configure Claude Code for
  their 500K context window.
  ([#154](https://github.com/raine/claude-code-proxy/pull/154))

## v0.1.39 (2026-09-10)

- OpenCode Go users can select 14 additional models, including Grok 4.6, GLM 5.3,
  GLM 5.3 Flash, LongCat 2.0, and Qwen 3.8 Flash. Use `opencode-go/grok-4.6`
  to select Grok through OpenCode Go.
  ([#145](https://github.com/raine/claude-code-proxy/pull/145))
- Fix OpenCode Go responses failing when the provider sends a harmless keepalive
  after completion. ([#145](https://github.com/raine/claude-code-proxy/pull/145))
- OpenCode Go now reports malformed response endings and late connection failures
  instead of marking affected streamed responses as successful.

## v0.1.38 (2026-09-09)

- Fix requests failing with an invalid Artifact tool schema in Claude Code 2.1.265+
  when using Codex. ([#141](https://github.com/raine/claude-code-proxy/issues/141),
  [#142](https://github.com/raine/claude-code-proxy/issues/142))

## v0.1.37 (2026-09-08)

- OpenCode Go requests work again instead of failing with a missing session header
  error. ([#137](https://github.com/raine/claude-code-proxy/issues/137),
  [#138](https://github.com/raine/claude-code-proxy/pull/138))

## v0.1.36 (2026-09-06)

- Codex users can select GPT-6 Astra with `gpt-6-astra` or its priority-tier
  `gpt-6-astra-fast` alias.
  ([#129](https://github.com/raine/claude-code-proxy/pull/129))
- Codex conversation continuation stays active after tool calls, avoiding
  unnecessary full-history uploads and reconnects when continuation is enabled.
  ([#118](https://github.com/raine/claude-code-proxy/issues/118),
  [#119](https://github.com/raine/claude-code-proxy/pull/119))
- Claude Code responses include request IDs, including on errors, so transcript
  tools can avoid double-counting usage and failed requests are easier to trace.
  ([#104](https://github.com/raine/claude-code-proxy/issues/104),
  [#105](https://github.com/raine/claude-code-proxy/pull/105))
- Nix builds avoid dependency download failures caused by crates.io API rate limits.

## v0.1.35 (2026-08-19)

- Grok web search works reliably with Claude Code, preserves other tools, and
  renders results across clients.
  ([#112](https://github.com/raine/claude-code-proxy/pull/112))
- Grok honors the requested reasoning effort on OpenAI-compatible routes.
- Codex and OpenCode Go streams handle connection failures, rate-limit updates,
  and output limits more reliably.
  ([#103](https://github.com/raine/claude-code-proxy/pull/103))

## v0.1.34 (2026-08-12)

- Grok users can select Grok 4.6 with the `grok-4.6` model name.

## v0.1.33 (2026-08-11)

- OpenCode Go users can select GLM 5, Kimi K2.5, Qwen 3.8 Max, and Qwen 3.5
  Plus. ([#102](https://github.com/raine/claude-code-proxy/pull/102))
- Codex WebSocket streams stay connected during long quiet responses and retry
  automatically when keepalive traffic fails.
- Codex connection failures preserve their specific error messages, making
  transport problems easier to diagnose.
  ([#100](https://github.com/raine/claude-code-proxy/pull/100))

## v0.1.32 (2026-08-03)

- Kimi subagents and multimodal messages with mixed text and images work instead
  of failing with an invalid content-part error.
  ([#98](https://github.com/raine/claude-code-proxy/issues/98),
  [#99](https://github.com/raine/claude-code-proxy/pull/99))

## v0.1.31 (2026-08-02)

- OpenCode Go subscriptions can power Claude Code with supported OpenAI, Google,
  and Anthropic models through the new OpenCode Go provider.
- Codex HTTP responses stream as they arrive, remain active during quiet periods,
  and recover safely from temporary failures before model output begins.
  ([#51](https://github.com/raine/claude-code-proxy/pull/51))
- OpenAI-compatible requests preserve the caller's parallel tool-call setting
  across Codex, Kimi, and Grok routes.
- Claude Code agents sharing a session keep independent Codex continuation state,
  preventing one agent from consuming or replacing another agent's context.
  ([#96](https://github.com/raine/claude-code-proxy/pull/96))
- Overlapping Codex compaction requests preserve the correct conversation history
  and summary. ([#94](https://github.com/raine/claude-code-proxy/pull/94))
- Monitor session token totals remain accurate as older requests leave the recent
  request list or receive stale usage updates.

## v0.1.30 (2026-07-31)

- OpenAI-compatible clients can use Kimi, Grok, Cursor, or Codex through the
  optional `POST /v1/chat/completions` and `POST /v1/responses` endpoints, with
  support for streaming, reasoning, function tools, usage, and provider routing.
- Codex users can transcribe audio through the optional OpenAI-compatible
  `POST /v1/audio/transcriptions` endpoint using the existing Codex sign-in.
  Enable it with `codex.transcriptionsApi` or
  `CCP_CODEX_TRANSCRIPTIONS_API=1`.
- Codex token estimates accurately count CJK text, long identifiers, minified
  code, and base64-like content, improving context and compaction decisions.
  ([#90](https://github.com/raine/claude-code-proxy/pull/90))
- Codex WebSocket sessions remain reliable under high concurrency instead of
  failing with 403 upgrade rejections.
  ([#87](https://github.com/raine/claude-code-proxy/issues/87),
  [#88](https://github.com/raine/claude-code-proxy/pull/88))

## v0.1.29 (2026-07-30)

- Codex honors required, disabled, and single-tool choices from Claude Code, and
  disables parallel tool calls when requested.
  ([#89](https://github.com/raine/claude-code-proxy/pull/89))

## v0.1.28 (2026-07-29)

- OpenAI-compatible clients can generate and edit images with `gpt-image-2`
  through optional Codex Images API routes using the existing ChatGPT sign-in.
  ([#85](https://github.com/raine/claude-code-proxy/pull/85))
- Codex streams show estimated input usage from the start and exact usage at
  completion, keeping Claude Code's live token counters useful.
  ([#86](https://github.com/raine/claude-code-proxy/pull/86))

## v0.1.27 (2026-07-29)

- Grok streams remain reliable during long responses, keepalive events, and
  output-token truncation instead of failing after partial output.
- Forced Codex web searches keep the selected model, so Luna searches no longer
  switch to Sol, while preserving domain filters and search usage reporting.
  ([#53](https://github.com/raine/claude-code-proxy/pull/53))
- Codex WebSocket connections honor `HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`,
  and `NO_PROXY`, restoring standard non-TUN HTTP proxy support.
  ([#83](https://github.com/raine/claude-code-proxy/pull/83))

## v0.1.26 (2026-07-28)

- Standard OpenAI clients can use Codex through the optional
  `POST /v1/chat/completions` endpoint, with streaming, reasoning effort, and
  structured output support.
- Cursor Agent works with current client versions and restores text, thinking,
  usage, model mode, and fast-mode handling.
- Claude Code's `claude-opus-5` model name routes correctly through Codex and
  Kimi.
- Claude Code's automatic security-review classifier can use a dedicated model
  configured with `CCP_AUTO_REVIEW_MODEL` or `autoReviewModel`.
  ([#72](https://github.com/raine/claude-code-proxy/pull/72))
- Codex retries empty successful completions and returns a clear error if no
  usable response arrives. ([#70](https://github.com/raine/claude-code-proxy/pull/70),
  [#71](https://github.com/raine/claude-code-proxy/pull/71))
- Grok handles images in user messages and tool results without failing requests.
  Images are omitted by default, with opt-in vision through
  `CCP_GROK_TOOL_IMAGE`. Traffic captures redact image payloads.
  ([#69](https://github.com/raine/claude-code-proxy/pull/69))
- Nix builds use vendored dependencies for reproducible sandboxed builds.
  ([#80](https://github.com/raine/claude-code-proxy/pull/80))

## v0.1.25 (2026-07-24)

- Kimi users can select Kimi K3 with the `kimi-k3` or `k3` model name, including
  its one-million-token context window and `max` reasoning effort.
  ([#79](https://github.com/raine/claude-code-proxy/pull/79))
- The monitor shows active native Codex compaction requests with a dedicated
  `compacting` status.
- The new [documentation site](https://claude-code-proxy.raine.dev) provides
  setup guides, provider details, configuration references, troubleshooting,
  and an `llms.txt` version for coding agents.

## v0.1.24 (2026-07-23)

- Codex optionally preserves conversation continuity across Claude Code
  compaction boundaries with native encrypted compaction artifacts. Enable it
  with `codex.serverCompaction` or `CCP_CODEX_SERVER_COMPACTION`.
- Native OpenAI Responses clients can use `POST /v1/responses` with existing
  Codex authentication, including JSON responses, SSE streaming, and automatic
  token refresh. Enable the endpoint with `codex.responsesApi` or
  `CCP_CODEX_RESPONSES_API=1`; it is disabled by default.

## v0.1.23 (2026-07-22)

- Codex WebSocket streaming handles pooled connections and HTTP fallback more
  reliably, preventing concurrent requests from blocking each other or sending
  the same request twice.
- Codex errors preserve upstream status codes and optional retry timing, with
  clearer permission failures and safer WebSocket handshake diagnostics.
- Codex streaming limits oversized events and error responses, preventing
  malformed or stalled upstream responses from consuming unbounded memory.

## v0.1.22 (2026-07-20)

- Grok accepts request metadata and tool-result references sent by current Claude
  Code versions while continuing to reject malformed and unknown fields.
  ([#56](https://github.com/raine/claude-code-proxy/pull/56))
- Gateway model discovery lists every configured provider model and Claude-style
  alias through `GET /v1/models`, making supported aliases available in Claude
  Code's model picker. ([#60](https://github.com/raine/claude-code-proxy/issues/60),
  [#61](https://github.com/raine/claude-code-proxy/pull/61))
- Codex preserves supported base64 images in tool results while keeping mixed
  text, image, error, and fallback content in its original order.
  ([#59](https://github.com/raine/claude-code-proxy/pull/59))
- Codex requests continue after the included usage limit when account credits
  remain available. ([#68](https://github.com/raine/claude-code-proxy/pull/68))
- Codex compaction requests cap reasoning effort at `low` to reduce latency and
  reasoning-token usage. `CCP_COMPACT_EFFORT` can choose a different cap or
  disable the behavior. ([#67](https://github.com/raine/claude-code-proxy/pull/67))

## v0.1.21 (2026-07-15)

- The monitor shows session token activity trends at common terminal widths,
  making throughput history visible without an extra-wide window.

## v0.1.20 (2026-07-15)

- The monitor reliably shows project names for Claude Code sessions and keeps
  them visible as requests are sequenced.
- Keyboard navigation scrolls session and recent-request tables to keep the
  selected row visible.
- Pressing `q` asks for confirmation before gracefully shutting down the proxy.
- Compact monitor layouts show more project, provider, model, effort, and token
  details without requiring a wider terminal.

## v0.1.19 (2026-07-15)

- The monitor shows project and session context at more terminal widths while
  preserving key request details in narrower layouts.

## v0.1.18 (2026-07-15)

- Codex preserves encrypted reasoning across turns, improving continuity when
  conversation history is replayed. ([#52](https://github.com/raine/claude-code-proxy/pull/52))
- The new `demo` command opens the interactive monitor with simulated traffic,
  without starting a proxy server or requiring provider credentials.
- Session rows show project names and output-token activity over time, making
  concurrent sessions and usage bursts easier to identify.
- Monitor tables adapt more consistently across terminal sizes and keep important
  request details readable in compact layouts.
- The monitor stays visible during graceful shutdown and shows progress until the
  proxy finishes draining connections.

## v0.1.17 (2026-07-14)

- The proxy can listen on a configurable IP address through `CCP_BIND_ADDRESS`
  or `bindAddress`, enabling protected access from containers and remote hosts.
  ([#48](https://github.com/raine/claude-code-proxy/pull/48))
- Model names with context-window hints such as `[1m]` route correctly across
  providers. ([#50](https://github.com/raine/claude-code-proxy/pull/50))
- The monitor reports more accurate output rates by measuring generation time
  and excluding requests without complete usage and timing data.

## v0.1.16 (2026-07-13)

- GPT-5.6 Luna requests work without a custom User-Agent instead of failing with
  a model unavailable error.
  ([#45](https://github.com/raine/claude-code-proxy/issues/45))
- Canceled or replaced Codex prompts cannot interrupt later turns with stale
  continuation state.
- GPT-5.6 setup examples use a 272K compaction window to stay within the current
  ChatGPT context limit.
- Homebrew installations can run the proxy at login as a background service with
  `brew services start claude-code-proxy`.
  ([#44](https://github.com/raine/claude-code-proxy/pull/44))

## v0.1.15 (2026-07-12)

- Codex function tools preserve optional parameters, preventing unintended tool
  arguments and incorrect agent isolation choices.
  ([#43](https://github.com/raine/claude-code-proxy/issues/43))
- Forced Codex web searches return live results while preserving allowed and
  blocked domain filters.
  ([#26](https://github.com/raine/claude-code-proxy/issues/26))
- Codex credentials are stored and refreshed independently from the native Codex
  CLI, preventing either application from invalidating the other's login. Users
  who relied on the native Codex login must sign in to the proxy once after
  upgrading.
- [Expanded guidance](https://github.com/raine/claude-code-proxy/#switching-models-and-backends)
  explains how to switch models within the proxy and how to switch between the
  proxy and direct Anthropic.

## v0.1.14 (2026-07-12)

- Codex hosted web searches work when Claude Code routes them through the Luna
  small model. ([#26](https://github.com/raine/claude-code-proxy/issues/26),
  [#35](https://github.com/raine/claude-code-proxy/pull/35))
- Codex context-window errors trigger Claude Code's compaction flow instead of
  ending the request. ([#29](https://github.com/raine/claude-code-proxy/pull/29))
- Codex requests fall back to HTTP after WebSocket handshake failures while
  preserving live streaming for established connections.
  ([#39](https://github.com/raine/claude-code-proxy/pull/39))
- Codex HTTP and WebSocket failures retain upstream status codes and error
  details, making failures clearer and more actionable.
  ([#40](https://github.com/raine/claude-code-proxy/pull/40))

## v0.1.13 (2026-07-12)

- Grok users can sign in on headless hosts with `grok auth device`.
  ([#38](https://github.com/raine/claude-code-proxy/pull/38))
- Grok tool calls accept Claude Code's prompt-cache markers, preventing errors
  when switching to Grok during a tool-using session.
  ([#37](https://github.com/raine/claude-code-proxy/pull/37))
- Codex hosted web searches return their result links and citations to Claude
  Code instead of appearing to produce zero results.
  ([#10](https://github.com/raine/claude-code-proxy/issues/10))
- Codex authentication refresh is coordinated across concurrent requests and
  automatically recovers live WebSocket requests after credentials expire.
- Codex requests recover more reliably from temporary upstream failures,
  connection resets, overloads, and long-running responses.

## v0.1.12 (2026-07-12)

- Codex hosted web searches work with GPT-5.6 models instead of failing with an
  unsupported tool error. ([#26](https://github.com/raine/claude-code-proxy/issues/26),
  [#35](https://github.com/raine/claude-code-proxy/pull/35))
- Codex WebSocket connection timeouts are retried automatically, reducing
  interrupted requests.

## v0.1.11 (2026-07-11)

- Grok subscriptions can power Claude Code through browser login, with support for
  Grok 4.5 and Composer 2.5 Fast, streaming, thinking, tools, and token counts.
- Codex WebSocket requests recover from handshake failures and stay marked active
  until the full response body finishes streaming.
- The monitor shows local timestamps, clearer request status and detail indicators,
  more compact columns, arrow-key pane navigation, and an uncluttered display.
- Forward Claude Code's `max` effort as Codex `reasoning.effort: "max"` so
  GPT-5.6 can use its highest supported reasoning level instead of silently
  receiving `xhigh`. ([#28](https://github.com/raine/claude-code-proxy/pull/28))

## v0.1.10 (2026-07-10)

- Claude Code requests using Opus 4.8, Sonnet 5, and Fable 5 model names can
  route through Codex

## v0.1.9 (2026-07-10)

- Claude model aliases use the matching GPT-5.6 tier through Codex: Haiku uses
  Luna, Sonnet uses Terra, and Opus uses Sol.
- GPT-5.6 Codex requests preserve reasoning context and support system guidance
  and tools through the Responses Lite API.
- The dashboard shows requested effort and resolved upstream models, making
  routing decisions easier to inspect.

## v0.1.8 (2026-07-09)

- Codex requests can use `gpt-5.6-sol`, `gpt-5.6-terra`, and `gpt-5.6-luna`,
  including `-fast` variants.
- The default Codex setup uses `gpt-5.6-sol` with `gpt-5.6-luna` as the small
  fast model and a 372K compaction window.

## v0.1.7 (2026-07-06)

- Codex `Read` tool calls get clearer offset guidance and recover from clearly
  invalid large offsets, reducing stalled sessions caused by mistaken
  line-number reads.
- The monitor keeps request lists accurate when a client disconnects or abandons
  a request.

## v0.1.5 (2026-07-03)

- Claude Code's `xhigh` and `max` effort settings now work with Codex and Kimi
  requests instead of being rejected or downgraded unexpectedly.
  ([#20](https://github.com/raine/claude-code-proxy/pull/20))
- Codex receives clearer `Read` tool guidance for line offsets, reducing
  incorrect follow-up reads on large files.
  ([#22](https://github.com/raine/claude-code-proxy/pull/22))

## v0.1.4 (2026-07-01)

- Codex WebSocket streams recover when a pooled continuation connection closes
  before the final response, retrying the turn with full context instead of
  failing the session.

## v0.1.3 (2026-07-01)

- Codex WebSocket streams deliver live text and reasoning progress while reusing
  pooled session continuations to reduce repeated upstream input.
- Codex stream recovery handles retryable startup failures, context-window
  errors, stale continuations, completed tool-call disconnects, stalled `Read`
  arguments, quiet upstream turns, and completed-turn stop reasons.
- Codex gateway requests and tool result translation use accepted payload shapes
  and preserve omitted-block markers for malformed text and image result
  content.

## v0.1.2 (2026-06-30)

- Codex WebSocket continuations recover from streams that only deliver rate
  limit or control events, preventing Claude Code sessions from waiting
  indefinitely on a stalled upstream response.

## v0.1.1 (2026-06-30)

- Codex reasoning summaries are now surfaced as thinking blocks in the response
  stream, so you can see the model's reasoning in your Claude Code session
  when reasoning effort is enabled. Set `codex.reasoningSummary` or
  `CCP_CODEX_REASONING_SUMMARY` to `off` or `none` to suppress summary display
  while keeping reasoning effort active. (Thanks @samot-gc!)
- Codex transport errors (WebSocket connection failures, etc.) now show the
  actual error message instead of a generic "Upstream error", making
  connection issues easier to diagnose.

## v0.1.0 (2026-06-30)

- Ships the native Rust implementation as the release binary.
- Adds the default monitor TUI for `serve`.
- Improves diagnostics with failed-response captures and clearer monitor
  request details.

## v0.0.22 (2026-06-24)

- Codex requests now retry more transient stream and overload failures, making temporary upstream errors less likely to interrupt Claude Code sessions. ([#15](https://github.com/raine/claude-code-proxy/issues/15))
- Codex can now recover stalled `Read` tool calls that previously left Claude Code waiting on incomplete streamed arguments.
- Cursor tool calls are recovered more reliably when Cursor returns XML-style tool use, improving compatibility with Claude Code tools.
- Cursor auth can now be isolated with `CCP_CONFIG_DIR`, so separate proxy configs can keep separate Cursor logins.
- Cursor `composer-2.5` requests now stay in non-fast mode unless fast mode is explicitly requested. ([#17](https://github.com/raine/claude-code-proxy/issues/17), [#18](https://github.com/raine/claude-code-proxy/pull/18))

## v0.0.21 (2026-06-15)

- Forced Codex web search requests now use hosted web search correctly, fixing repeated upstream `Tool choice 'function' not found in 'tools' parameter.` errors. ([#10](https://github.com/raine/claude-code-proxy/issues/10))

## v0.0.20 (2026-06-15)

- Cursor's generic `cursor`, `cursor-agent`, `cursor-plan`, and `cursor-ask` aliases now use Cursor default model selection instead of forcing Composer 2.5 fast mode.

## v0.0.19 (2026-06-14)

- Codex now supports Claude Code hosted web search through Codex's native web search, including domain filters and search usage accounting. ([#10](https://github.com/raine/claude-code-proxy/issues/10))

## v0.0.18 (2026-06-09)

- Cursor sessions now stop heartbeat traffic after streams close, reducing stray connection errors.
- Codex now treats runtime system messages as developer guidance instead of assistant output, preventing Claude Code reminders from being repeated.

## v0.0.17 (2026-06-08)

- Added Cursor Agent as a provider, including login, model selection, ask mode, plan mode, and session continuation.
- Cursor users can select models from the Cursor catalog with `cursor:<model-id>`, `cursor-plan:<model-id>`, and `cursor-ask:<model-id>` aliases.

## v0.0.16 (2026-06-02)

- Codex now uses WebSocket transport by default
- Codex sessions can opt in to append-only continuation with `previous_response_id`, reducing repeated upload size on compatible turns.
- `CCP_TRAFFIC_LOG=1` writes redacted per-request traffic captures to help debug sessions.
- Codex request logging now includes size summaries and image warnings to make compaction and large requests easier to diagnose.
- README guidance for Codex context limits and `[1m]` model suffixes is clearer.

## v0.0.15 (2026-05-30)

- Anthropic requests that omit `stream` now receive JSON responses, fixing Claude Code `/model` validation through the proxy.

## v0.0.14 (2026-05-30)

- Codex streaming now stays responsive during long `Read` tool calls by sending keepalive pings while tool arguments are buffered.
- Truncated Codex streams now return a clear error instead of appearing to finish successfully with incomplete tool calls.
- Stalled Codex requests now time out and retry when response headers never arrive, with clearer diagnostics for slow upstream responses.

## v0.0.13 (2026-05-14)

- Windows users can now download prebuilt `windows-amd64` and `windows-arm64` release archives.

## v0.0.12 (2026-05-12)

- Codex requests can now use `gpt-5.3-codex-spark` as a supported model. ([#14](https://github.com/raine/claude-code-proxy/pull/14))

## v0.0.11 (2026-05-12)

- Claude-style aliases such as `haiku`, `sonnet`, and `opus` now default to Codex while still following the provider already active in the current Claude Code session.
- Mixed Codex and Kimi sessions now keep background alias and token-count requests on the right provider instead of unexpectedly switching providers.
- Tool results with images, errors, or unsupported blocks are handled more safely, reducing malformed upstream requests.

## v0.0.10 (2026-05-06)

- Codex requests can now use `codex.serviceTier` or `CCP_CODEX_SERVICE_TIER` to request a service tier; `fast` is sent upstream as `priority`.
- Codex model names can now include `-fast`, such as `gpt-5.4-fast[1m]`, to request fast mode per request without restarting the proxy.
- Codex's upstream endpoint can now be overridden with `codex.baseUrl` or `CCP_CODEX_BASE_URL`.

## v0.0.9 (2026-05-03)

- Kimi debugging overrides now use `CCP_KIMI_OAUTH_HOST` and `CCP_KIMI_BASE_URL`, matching the proxy's `CCP_` environment variable naming.

## v0.0.8 (2026-04-30)

- Added exponential backoff retry on upstream 429 errors, respecting
  `Retry-After` headers when present
- Added `config.json` as an alternative to environment variables (read from
  `~/.config/claude-code-proxy/config.json` on macOS, XDG-compliant on Linux)
- Made the `originator` and `User-Agent` headers configurable via new env vars
  (`CCP_CODEX_ORIGINATOR`, `CCP_CODEX_USER_AGENT`, `CCP_KIMI_USER_AGENT`,
  `CCP_ORIGINATOR`, `CCP_USER_AGENT`) and the config file
- Codex now sends a default `User-Agent: claude-code-proxy/<version>` header

## v0.0.7 (2026-04-25)

- Some security hardening inspired by [#5](https://github.com/raine/claude-code-proxy/pull/5)

## v0.0.6 (2026-04-25)

- Added support for `gpt-5.5`, and `opus`/`claude-opus-4-7` aliases now map to
  `gpt-5.5` instead of `gpt-5.4`
- Model names with a `[1m]` context suffix (e.g. `gpt-5.4[1m]`) are now
  accepted and stripped before routing, so Claude Code's larger-context model
  variants work without errors
- Documented how to switch between the proxy and direct Anthropic in the README

## v0.0.5 (2026-04-22)

- Added `CCP_CODEX_MODEL` and `CCP_CODEX_EFFORT` environment variables to
  override the model and reasoning effort for Codex requests
  ([#2](https://github.com/raine/claude-code-proxy/pull/2))
- Added `claude-sonnet-4-6` and additional model aliases so more Claude-style
  model names resolve correctly
- Improved request logging with usage summaries, time-to-first-byte metrics, and
  stream completion details for easier debugging
- Client disconnections during streaming are now handled gracefully

## v0.0.4 (2026-04-20)

- Kimi: reasoning content is now preserved across turns as Anthropic thinking
  blocks, so Claude Code sees the model's thinking and multi-turn reasoning
  stays coherent
- Kimi: thinking is always enabled

## v0.0.3 (2026-04-20)

- Renamed to `claude-code-proxy` to reflect multi-provider support
- Added Kimi (kimi.com) as a provider, with device-code login via the install
  script and support for Kimi's chat models
- Requests are now routed to providers based on the requested model, so a single
  proxy can serve both Codex and Kimi models simultaneously
- Improved token counting accuracy and fixed cached token usage reporting
- Added MIT license

## v0.0.2 (2026-04-19)

- Accept Claude-style model aliases (`haiku`, `sonnet`, `opus`, and `claude-*`
  names), resolving them to the appropriate upstream model so portable configs
  and subagents work without edits
- Fix malformed streamed Read tool arguments that Claude Code would reject when
  upstream emitted an empty `pages` field

## v0.0.1 (2026-04-19)

Initial release.
