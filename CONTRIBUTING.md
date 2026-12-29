---
{
  "@context": "https://nxdlang.org/schema",
  "doc_id": "RO910",
  "title": "RO910 Contributing",
  "description": "How to contribute to NXD",
  "layer": "Root",
  "category": "Contributing",
  "keywords": ["contributing", "compiler", "development", "community"],
  "doc_version": "1.1",
  "status": "active"
}
---

# RO910 CONTRIBUTING.md

## Welcome

Thank you for your interest in contributing to NXD.

NXD is an experimental, statically typed programming language
with a Rust-native compiler and a multi-backend architecture.

Contributions are welcome in:

- Compiler development
- Semantic analysis
- Diagnostics
- Backend implementations
- Language tooling
- Cross-platform testing
- Documentation
- Language specifications

NXD is under active development. Language behavior and
implementation details may change as the project matures.

---

## 1. Code of Conduct

All contributors must follow the project's
[Code of Conduct](CODE_OF_CONDUCT.md).

Technical disagreements are welcome when conducted
respectfully and constructively.

---

## 2. Development Architecture

NXD uses a Rust-native compiler pipeline:

NXD Source
→ Scanner
→ Parser
→ AST
→ Lowering
→ IR
→ Semantic Analysis
→ Backend Transpilation

The active transpilation backend is Nim.

D and Elixir are planned backend targets.

Language semantics are defined by NXD's specifications,
not by the behavior of any individual backend.

### Related Projects

- `nxd_language`: Compiler and language semantics
- `nxdlang_lsp`: Language Server Protocol implementation
- `nxd-extension`: VS Code integration
- `nxdlang.org`: Project website
- `nxd-rust-frontend`: Archived frontend reference

The active compiler implementation is authoritative.

---

## 3. Getting Started

### Development Requirements

Compiler contributors should have:

- Git
- Rust and Cargo
- Nim for applicable backend validation
- A suitable development editor

Clone the repository:

git clone https://github.com/GTS-AppliedTech/nxd_language.git

cd nxd_language

### Build

cargo build

### Run Tests

cargo test --locked

cargo test --locked --all-targets

### Formatting

cargo fmt --all --check

### Linting

cargo clippy --all-targets

Existing formatting or lint warnings should be
distinguished from warnings introduced by a contribution.

Do not modify unrelated code solely to eliminate
pre-existing warnings.

---

## 4. Contribution Opportunities

Contributors are encouraged to browse GitHub Issues.

Useful labels include:

- `good first issue`
- `help wanted`
- `compiler`
- `diagnostics`
- `semantic-analysis`

Contributions should generally address one clearly
defined problem.

Related functionality may be divided into smaller
issues to simplify implementation and review.

---

## 5. Language Specifications

NXD follows a specification-first development model.

Changes to language semantics must:

1. Reference the relevant specification.
2. Explain the proposed behavior.
3. Include examples.
4. Consider ownership and type-system implications.
5. Consider backend compatibility.
6. Identify necessary diagnostics.
7. Receive maintainer review before implementation.

Do not introduce language behavior solely to match
Nim, D, Elixir, Rust, or another programming language.

The NXD specification defines the intended semantics.

---

## 6. Compiler Contributions

Compiler changes should preserve the separation between:

- Lexical analysis
- Parsing
- AST construction
- IR lowering
- Semantic validation
- Diagnostic generation
- Backend emission

Avoid duplicating language semantics across compiler stages.

Changes should follow established module organization
and reuse existing compiler infrastructure where appropriate.

### Source Spans

Compiler diagnostics must preserve accurate source locations.

Use NXD's existing SourceSpan infrastructure rather than
introducing independent source-position representations.

---

## 7. Diagnostic Contributions

The authoritative diagnostic inventory is:

[Compiler Diagnostics](docs/compiler/COMPILER_DIAGNOSTICS.md)

### Diagnostic Conventions

- Existing diagnostic identifiers must be preserved.
- New diagnostics must be documented.
- RESERVED identifies diagnostics not yet implemented.
- Remove RESERVED only after implementation and testing.
- Warnings must not prevent compilation.
- Errors must use the appropriate compiler diagnostic category.
- Diagnostics should provide actionable explanations.
- Source spans must identify the relevant offending construct.

Specific diagnostics should take precedence over generic
fallback diagnostics where appropriate.

Do not duplicate compiler semantic validation inside
the Language Server.

The LSP consumes compiler validation results and translates
them into editor-compatible diagnostics.

---

## 8. Regression Testing

Contributions that change compiler behavior should include
appropriate regression tests.

Tests should cover:

- Valid input
- Invalid input
- Expected diagnostic identifiers
- Relevant source spans
- Existing behavior that must remain unchanged

For backend changes, include generated-output validation
where applicable.

For warning diagnostics, verify that compilation continues.

A passing test suite does not automatically establish
cross-platform runtime compatibility.

---

## 9. Pull Requests

Before submitting a pull request:

1. Review existing issues.
2. Reference the issue being addressed.
3. Keep changes focused.
4. Include relevant regression tests.
5. Update authoritative documentation when necessary.
6. Run applicable formatting and test checks.
7. Document known limitations.

### Pull Request Description

Include:

- Summary
- Related issue
- Implementation details
- Tests performed
- Documentation changes
- Known limitations

### Review Process

Pull requests are reviewed for:

- Correctness
- Architectural consistency
- Specification compliance
- Diagnostic accuracy
- Regression coverage
- Backend independence
- Maintainability

Maintainers may request changes before merging.

---

## 10. Language Server and Editor Testing

Community testing is encouraged across supported
operating systems, architectures, and editors.

Testing reports should identify:

- Operating system and version
- CPU architecture
- Editor and version
- NXD LSP version
- Binary target
- Integration method
- Features tested
- Relevant logs or reproduction steps

Successful compilation does not establish runtime compatibility.

See the [NXD Language Server Compatibility Guide](https://github.com/GTS-AppliedTech/nxdlang_lsp/blob/main/docs/COMPATIBILITY.md), in the `nxdlang_lsp` repository,
for verified environments, supported editors, and community
testing requirements.

---

## 11. Documentation Contributions

Documentation contributions should:

- Preserve established document identifiers.
- Follow existing metadata conventions.
- Use Markdown.
- Maintain consistent terminology.
- Reference authoritative specifications.
- Avoid duplicating diagnostic inventories.
- Preserve existing technical meaning.

Documentation changes should not silently redefine
language semantics.

---

## 12. Commit Messages

Use concise, descriptive commit messages.

Examples:

docs: clarify compiler architecture

fix: correct parser diagnostic span

feat: implement semantic validation

test: add unused import regression coverage

---

## 13. Licensing

Contributions are made under the project's MIT License.

By submitting a contribution, contributors agree that
their work may be distributed under that license.

---

## 14. Questions and Discussions

For questions, proposals, or implementation discussions,
open a GitHub Issue or participate in an existing discussion.

Contributors are encouraged to ask questions before
implementing substantial language-design changes.