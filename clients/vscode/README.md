# LSPF Analysis for VS Code

Spot complex functions as you type. LSPF Analysis ranks functions in the
current file by code health and shows which metrics lowered each score.

Supported languages: **C++**, **Java**, **JavaScript**, **Python**, **Rust**,
**TypeScript**, and **TSX**. Java classes and interfaces also get design scores.

## Getting started

Install the extension in VS Code 1.106.0 or later and open a supported file.
The bundled [language server][project] starts automatically. You don't need
to install Rust or configure another LSP client.

- Open **Explorer → Code Health** to see the lowest scores first. Click a
  function to jump to its definition, or expand it to compare metrics with
  their thresholds.
- Hover over a **function name** to see its score and measurements, including
  cognitive and cyclomatic complexity.
- Hover over the **status bar** score to see how many functions fall into
  each grade and jump to the lowest-scoring ones.
- Open **Problems** to review warnings and errors. Search for `lspfAnalysis`
  in Settings to adjust thresholds without restarting.

[How scoring works][scoring] · [Report an issue][issues]

## 简体中文

LSPF Analysis 在你编写代码时分析当前文件，按健康度从低到高列出函数，
并标出拉低评分的指标，帮你判断哪些函数值得优先重构。

支持 **C++**、**Java**、**JavaScript**、**Python**、**Rust**、
**TypeScript** 和 **TSX**。Java 类和接口还支持设计评分。

在 VS Code 1.106.0 或更高版本中安装扩展，打开受支持的源文件即可开始分析。
扩展内置语言服务器，无需安装 Rust 或配置其他 LSP 客户端。

- 打开**资源管理器 → 代码健康度**，优先查看低分函数。点击函数名可跳转到定义，
  展开条目可对比各项指标的实测值和阈值。
- 将鼠标悬停在**函数名**上，查看评分、认知复杂度、圈复杂度等指标。
- 将鼠标悬停在**状态栏**的评分上，查看各等级的函数数量，或直接跳转到低分函数。
- 在**问题**面板查看警告和错误。在设置中搜索 `lspfAnalysis` 即可调整阈值，无需重启。

[完整中文文档][readme-zh] · [评分原理][scoring-zh] · [反馈问题][issues]

## What you can inspect

The interface, hovers, and diagnostics follow VS Code's display language
(English or Simplified Chinese). The **Code Health** toolbar switches between
quality order and source order.

Function health uses four pillars. Each pillar takes the lowest score among
its metrics, then the pillars are combined into an overall score.

| Pillar | Metrics |
| --- | --- |
| Control flow | Cognitive complexity and cyclomatic complexity |
| Size | Statements, measured as logical lines |
| Vocabulary load | Working memory and Halstead difficulty |
| Interface | Parameter count |

Scores use a 0–100 scale, with higher scores indicating better code health.
The four grades are **A** (80 or above), **B** (50 to below 80), **C** (25 to
below 50), and **D** (below 25).

Java class health uses weighted methods per class, public method count, and
public attribute count. The class scoring thresholds are based on Java
studies; C++ class metrics do not currently contribute to health scores.
The Explorer tree lists functions, while class details appear in hovers.

Use the scores to guide code review and refactoring. The
[scoring formulas, research references, and coverage limits][scoring] explain
how the measurements are combined and which language constructs are covered.

## Settings

Open Settings and search for `lspfAnalysis`, or use the Settings link in the
status bar hover. Scoring and diagnostic settings apply without restarting.

| Setting | Default | Meaning |
| --- | --- | --- |
| `lspfAnalysis.health.complexityThreshold` | 15 | Cognitive complexity scoring 50 |
| `lspfAnalysis.health.cyclomaticThreshold` | 10 | Cyclomatic complexity scoring 50 |
| `lspfAnalysis.health.lengthThreshold` | 30 | Statements scoring 50 |
| `lspfAnalysis.health.workingMemoryThreshold` | 8 | Names held at once scoring 50 |
| `lspfAnalysis.health.halsteadDifficultyThreshold` | 12 | Halstead difficulty scoring 50 |
| `lspfAnalysis.health.parametersThreshold` | 4 | Parameter count scoring 50 |
| `lspfAnalysis.health.wmcThreshold` | 34 | Weighted methods per Java class scoring 50 |
| `lspfAnalysis.health.publicMethodsThreshold` | 14 | Public methods per Java class scoring 50 |
| `lspfAnalysis.health.publicAttributesThreshold` | 8 | Public attributes per Java class scoring 50 |
| `lspfAnalysis.health.qualityWarn` | 25 | Report a warning below this score |
| `lspfAnalysis.health.qualityError` | 10 | Report an error below this score |
| `lspfAnalysis.diagnostics.enabled` | `true` | Show diagnostics |
| `lspfAnalysis.diagnostics.perMetric` | `false` | Add hints for a low pillar score even when overall quality passes |
| `lspfAnalysis.diagnostics.file` | `false` | Report files whose overall score falls below the error threshold |
| `lspfAnalysis.statusBar.enabled` | `true` | Show the active file's code health |

The `lspfAnalysis.health.weights.*` settings control relative contributions.
Control flow, size, and vocabulary load each default to `1`; interface and
class design each default to `0.5`. Class design controls the contribution of
Java classes to the file score.

For troubleshooting, set the log level of the LSPF Analysis output channel to
Trace with **Developer: Set Log Level**. This shows the server's debug logs and
traces the protocol; `lspfAnalysis.trace.server` chooses between `messages`
and `verbose`.
`lspfAnalysis.server.path` selects a custom server binary; leave it empty to
use the bundled server. Reload the window after changing this path.

## Commands

Search for `LSPF Analysis` in the Command Palette:

- **Restart Server** restarts the language server.
- **Sort by Quality** lists functions with the lowest scores first.
- **Sort by Position** lists functions in source order.

The same sorting commands are available in the Code Health toolbar. Function
links in the tree and status bar navigate directly to the corresponding line.

## Platform support

Packages target Windows, macOS, Linux, and Alpine Linux, with separate x64
and ARM64 binaries. Install the VSIX matching the operating system and
architecture where the extension runs. The Linux server is statically linked
against musl, so it does not depend on the distribution's glibc version.
The extension requires a native language server and does not run directly in
the browser on vscode.dev.

## Support

Report bugs and request features in [GitHub Issues][issues]. Include the
extension version, VS Code version, operating system and architecture, and a
small source example that reproduces the problem. For startup problems,
check **View → Output → LSPF Analysis** and include the relevant log lines.
Remove private source code and sensitive paths before sharing logs.

Release notes are in the [changelog][changelog].

## Building it yourself

From `clients/vscode`, with the Rust and C toolchains installed:

```console
npm ci
npm run package
```

To select a target explicitly:

```console
npm run package -- --target darwin-arm64
```

Targets: `win32-x64`, `win32-arm64`, `darwin-x64`, `darwin-arm64`,
`linux-x64`, `linux-arm64`, `alpine-x64`, `alpine-arm64`. Cross compilation
needs the matching Rust target and a C toolchain and linker for it, since the
tree-sitter grammars are C. Linux and Alpine targets build with `musl-gcc`,
from the `musl-tools` package on Debian and Ubuntu.
Install the resulting VSIX through **Extensions → … → Install from VSIX**.

For a preview package, run `npm run package:pre-release` instead. See the
[publishing guide][publishing] for pre-release uploads and versioning.

## License

[MPL-2.0][license].

[readme-zh]: https://github.com/meymchen/lspf-analysis/blob/main/clients/vscode/README.zh-CN.md
[project]: https://github.com/meymchen/lspf-analysis
[scoring]: https://github.com/meymchen/lspf-analysis#what-it-reports
[scoring-zh]: https://github.com/meymchen/lspf-analysis/blob/main/README.zh-CN.md#评分公式
[issues]: https://github.com/meymchen/lspf-analysis/issues
[changelog]: https://github.com/meymchen/lspf-analysis/blob/main/clients/vscode/CHANGELOG.md
[license]: https://github.com/meymchen/lspf-analysis/blob/main/clients/vscode/LICENSE
[publishing]: https://github.com/meymchen/lspf-analysis/blob/main/clients/vscode/PUBLISHING.md
