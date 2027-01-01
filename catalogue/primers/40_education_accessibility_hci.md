# Primer 40: Education, Accessibility & Human-Computer Interaction — Learning Systems, Assistive Tech & Ethical Interfaces

> Learning science, spaced repetition, item response theory, WCAG 2.2/ARIA, assistive technology, internationalization, HCI evaluation methods, and Rust UI/accessibility tooling.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Learning science, memory, spaced repetition, assessment | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |
| 2 | Adaptive practice, IRT/BKT, learning analytics ethics | [Primer 31 — Mathematics & Numerical Computing](31_mathematics_numerical_computing.md) |
| 3 | Accessibility, WCAG/ARIA, keyboard/screen readers, i18n | [Primer 34 — Data Engineering](34_data_engineering_analytics.md) |
| 4 | HCI evaluation methods and inclusive design | [Primer 33 — Cloud & Platform](33_cloud_devops_platform_engineering.md) |

Good learning and interface design is empirical: start from user needs, make accessibility a requirement, measure outcomes, and avoid dark patterns or surveillance.

## Learning science and spaced repetition

Effective learning uses retrieval practice (active recall), spacing (distributed practice), interleaving, elaboration, and timely feedback. Illusions of fluency (rereading, highlighting) feel productive but are weak for long-term retention. Design lessons around concrete examples, worked examples fading into practice, and frequent low-stakes retrieval.

**Spaced repetition algorithms:** the SM-2 algorithm updates difficulty factor (`EF`) after each review quality `q` (0-5): `EF' = EF + (0.1 - (5-q)*(0.08 + (5-q)*0.02))`, clamped `>= 1.3`; interval grows by `EF` for successful recalls. Modern schedulers (FSRS, memory-state models) predict recall probability `R(t,S)` from stability `S` and difficulty `D` and optimize parameters against review logs.

**Item Response Theory (IRT):** models probability of a correct response as function of latent ability `theta` and item parameters. The 1PL/Rasch model is `P(correct) = 1 / (1 + exp(-(theta - b)))`; 2PL adds discrimination `a`; 3PL adds guessing `c`. IRT enables adaptive testing (choose items near estimated ability), item calibration, and fairness analysis (DIF).

Knowledge tracing (BKT, DKT) models skill mastery over time (`P(L_t)` updates after observations). Use it to schedule practice, but validate on held-out learners and guard against historical bias.

## Accessibility and inclusive design

**WCAG 2.2** principles: Perceivable, Operable, Understandable, Robust (POUR). Success criteria include text alternatives, captions/transcripts, sufficient contrast (4.5:1 normal text, 3:1 large/UI), color not sole cue, resizable/reflow text, keyboard operability with visible focus, no keyboard traps, bypass blocks, consistent navigation, error identification/assistance, name/role/value for components, and status messages.

**ARIA** provides roles/states/properties for custom widgets, but **no ARIA is better than bad ARIA**: prefer native HTML elements (`button`, `a`, `input`, `label`, `dialog`), correct semantics, and keyboard support. Manage focus during modals/SPA navigation; announce dynamic updates with appropriate live regions (`polite`/`assertive`); avoid `aria-hidden` on focusable content. Support screen readers (NVDA, JAWS, VoiceOver, Orca), magnifiers, switch access, high contrast/forced colors, reduced motion, captions, and cognitive simplicity. Test with real assistive technology and users, not only automated axe checks.

## Internationalization and localization

Separate internationalization (i18n: message extraction, pluralization, date/number/currency formatting, bidi, locale-aware collation) from localization (translation content). Use ICU MessageFormat/Fluent semantics for plurals/genders/select; support RTL mirroring and text expansion. Avoid concatenating translated fragments; preserve placeholders; load locale data rather than hardcoding formats.

## HCI methods and interface engineering

Interaction design connects user goals to affordances, feedback, constraints, and error recovery. Usability heuristics (Nielsen): visibility of system status, match with real world, user control, consistency, error prevention, recognition over recall, flexibility, minimalist design, helpful error messages, help/documentation. Evaluate with:
- **Formative**: interviews, contextual inquiry, task analysis, paper prototypes.
- **Summative**: moderated usability tests (think-aloud), task success/time/error, SUS/NASA-TLX, A/B experiments, accessibility audits.
- **Quantitative**: telemetry with consent/privacy, funnel analysis, accessibility-tree tests.

Ethics: informed consent, data minimization, no dark patterns (forced continuity, confirmshaming), children's privacy (COPPA/GDPR-K), transparent algorithms, and accessibility as a civil right. Avoid surveillance-based engagement optimization.

## Rust UI, accessibility, and i18n crates

| Crate | Use |
|---|---|
| `dioxus` / `leptos` | Web/WASM/desktop UI frameworks |
| `egui` / `iced` | Immediate/retained-mode cross-platform GUI |
| `ratatui` | Terminal UIs (including this repo's quiz TUI) |
| `accesskit` | Cross-platform accessibility tree integration |
| `fluent` / `fluent-bundle` | Mozilla Fluent localization messages |
| `icu` (`icu_locale_core`, etc.) | Unicode CLDR locale, plural, date, and collation data |
| `unicode-segmentation` / `unicode-bidi` | Grapheme clusters and bidirectional text |
| `wasm-bindgen` / `web-sys` | Web platform bindings for Rust/WASM apps |

```rust
// Accessible-name concept in an immediate-mode UI (illustrative).
pub fn announce_status(messages: &mut Vec<String>, text: &str) {
    // Live-region equivalent: queue a concise status message for assistive tech.
    messages.push(text.to_string());
}

pub fn render_button(label: &str, enabled: bool) -> Option<&str> {
    if enabled { Some(label) } else { None }
}
```

## Testing and evaluation

- Automated accessibility checks (axe-core via Playwright, HTML linting) catch only a subset; manual keyboard, screen-reader, zoom/contrast, and reduced-motion testing are essential.
- Learning systems: test scheduling math deterministically, verify algorithm invariants, and run A/B tests with pre-registered outcomes and privacy review.
- i18n tests: pseudo-localization (expanded strings, brackets), plural/gender cases, bidi rendering, and missing-key checks.
- Usability: measure task success/error/time with confidence intervals, include participants with disabilities, and document findings.

## Hands-on exercises

1. Implement SM-2 and a simple FSRS-style scheduler; compare retention curves on simulated review logs.
2. Fit a 1PL Rasch model to synthetic responses and implement adaptive item selection.
3. Audit a web page against WCAG 2.2 AA and fix keyboard/focus/contrast/screen-reader issues.
4. Add Fluent/ICU pluralization and date/number formatting for three locales with pseudo-localization tests.
5. Run a moderated think-aloud usability test and produce prioritized findings with severity.
6. Build an accessible custom combobox/dialog with correct ARIA, keyboard behavior, and focus management.

## Further reading

- [W3C Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/)
- [W3C ARIA Authoring Practices Guide](https://www.w3.org/WAI/ARIA/apg/)
- [AccessKit project](https://accesskit.dev/)
- [Mozilla Fluent localization system](https://projectfluent.org/)
- [Unicode ICU documentation](https://unicode-org.github.io/icu/)
- [Rust `dioxus` documentation](https://docs.rs/dioxus/latest/dioxus/)
- [Rust `ratatui` documentation](https://docs.rs/ratatui/latest/ratatui/)
- [Nielsen Norman Group usability heuristics](https://www.nngroup.com/articles/ten-usability-heuristics/)
