# Comment and doc conventions

## 1. Comments

| Sigil | Where | Purpose |
|---|---|---|
| `//!` | top of `lib.rs` / `mod.rs` | What the module is, what it is not, one invariant |
| `///` | public items | Contract a caller can rely on; one-sentence summary first |
| `//` | inline | **Why**, not what: workarounds, non-obvious constraints, coupling |
| `// SAFETY:` | above every `unsafe` block | The invariant that makes it sound |

The library denies unsafe, so `// SAFETY:` is a guard, not a habit. If an
exception is ever approved, every block needs it.

### Forbidden

Delete on sight:

- Restating the code (`// increment counter`).
- Narrating the change (`// changed X to fix Y`). That belongs in a commit.
- Duplicating a doc comment in an inline comment.
- Repeating a rule defined elsewhere; link to it instead.
- TODOs without a condition or owner.
- Speculative "maybe" comments. State the constraint or delete it.
- Diff narration.

If removing a comment costs a future reader nothing, delete it. If the
code already says what, the comment must say why or be gone.

### Style

- Summary in third person singular ("Returns ...").
- Headings: `# Safety`, `# Panics`, `# Errors`, `# Examples`.
- `# Safety` is mandatory on every `pub unsafe fn`.
- Doctests when they buy something.
- `missing_docs` is not enabled; public API still needs a doc comment
  when the contract is not obvious.

## 2. Documentation

Docs in `docs/` are rule sheets, not prose essays.

- Bullets and tables over paragraphs.
- Imperative: "DO X", "DON'T Y", "`foo()` must Z".
- One rule per line. No chained "X because Y, and also Z".
- Link to another doc instead of restating a rule.
- Cut hedges: "note that", "it is important", "very", "quite".
- Prose only for numbered procedures and multi-line invariants.
- Do not repeat constants that live in code. State the rule; the value
  lives in the source. Repeat a value only when it is a user-facing
  promise or a design token.
- ASCII punctuation in prose: `-`, `"`, `'`, `...`, `x`, `->`.
  Proper nouns, theme names, and UI glyphs are exempt.
- Fenced code blocks get a language hint.
- Use repo-relative paths or links for code and docs.

## 3. Keeping docs true

- If a doc conflicts with the code, the code is right. Update the doc in
  the same change.
- Every new widget, option, theme, or behavior change updates the
  matching doc and the gallery.
- Update `docs/README.md` when the doc map changes.
- Update `AGENTS.md` when a hard rule or the edit-site map changes.
- Delete a line when deleting it costs a reader nothing.
