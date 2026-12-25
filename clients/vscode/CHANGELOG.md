# Changelog

## 0.2.2

- Count short-circuit operators (`??`, `??=`, `||=` and `&&=`) in cyclomatic
  complexity for JavaScript, TypeScript and TSX.
- Parse C++ format macros such as `PRIu64` and `PRIPID` next to string literals
  without reporting syntax errors.
- Count single Java lambda parameters even without parentheses. In Java and
  Python, lambda parameters no longer lower the enclosing function's interface
  score.
- Read the extension overview in English and Simplified Chinese on the
  Marketplace and Open VSX.

## 0.2.1

This is the first stable release on Visual Studio Marketplace. It includes
the analysis fixes from 0.2.0 and a smaller icon that meets the Marketplace
size limit.

## 0.2.0

This is the first stable release on Open VSX.

- Keep the first function's health score visible when the file has a syntax
  error that affects the entire parse tree.
- Stop counting empty parts of `for` loop headers as extra logical lines in
  JavaScript, TypeScript, and TSX.
- Analyze deeply nested code faster.

## 0.1.0 (preview)

- Analyze code health for C++, Java, JavaScript, Python, Rust, TypeScript,
  and TSX with a bundled language server.
- Show function measurements in hovers and report low scores in Problems.
- List functions in the Code Health tree, sorted by quality or source order.
- Show a file summary and navigation links in the status bar.
- Score Java classes and interfaces using class design metrics.
- Configure scoring thresholds, relative weights, and diagnostic visibility.
- Support English and Simplified Chinese throughout the extension.
