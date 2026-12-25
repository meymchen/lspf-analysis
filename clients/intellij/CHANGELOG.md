# Changelog

## 0.1.2

- Count short-circuit operators (??, ??=, ||= and &&=) in cyclomatic complexity
  for JavaScript, TypeScript and TSX.
- Parse C++ format macros such as PRIu64 and PRIPID next to string literals
  without reporting syntax errors.
- Count single Java lambda parameters even without parentheses. In Java and
  Python, lambda parameters no longer lower the enclosing function's interface
  score.
- Read the plugin overview in English and Simplified Chinese on the Marketplace.

## 0.1.1

- Keep the first function's health score visible when the file has a syntax
  error that affects the entire parse tree.
- Stop counting empty parts of `for` loop headers as extra logical lines in
  JavaScript, TypeScript, and TSX.
- Analyze deeply nested code faster.

## 0.1.0

- Use the public theme API and reject Internal API usage during release verification.
- Release native language server bundles for Windows, macOS, and Linux on x64
  and ARM64.
- Show function and class health in gutter hovers, the status bar, and the
  Code Health tool window for C++, Java, JavaScript, Python, Rust, TypeScript,
  and TSX.
- Require platform build 261.26222 or later, with no upper IDE version limit.
  CI verifies minimum versions; JetBrains Marketplace checks newer IDE builds.
- Publish signed packages with checksums and a manifest for each release.
- List Yuming Chen as the publisher, with a contact email and links to the
  publisher and plugin homepages.

## 0.1.0-rc.1

- Bundle the language server for Windows, macOS, and Linux on x64 and ARM64.
- Show function and class health in gutter hovers, the status bar, and the
  Code Health tool window.
- Support the JetBrains IDE family on platform builds 261.26222 through 262.*.
- Add verified release packages, signatures, checksums, and recovery using the
  original release artifacts.
