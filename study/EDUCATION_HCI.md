# Education, Accessibility & Human-Computer Interaction — Active Recall Q&A Bank

Companion to [Primer 40 — Education, Accessibility & HCI](../catalogue/primers/40_education_accessibility_hci.md). Covers learning science, spaced repetition, IRT, WCAG/ARIA, i18n, evaluation, and Rust UI/accessibility tooling.

<details><summary>Why is retrieval practice more effective than rereading?</summary>
Actively retrieving information strengthens memory traces and exposes gaps, while rereading creates an illusion of fluency without testing recall. Spacing and interleaving further improve long-term retention.
</details>

<details><summary>How does SM-2 schedule reviews?</summary>
Successive recalls increase the interval by the ease factor (initial steps 1 day, 6 days, then `interval * EF`), while failed recalls reset the interval. EF updates using quality responses and is clamped at 1.3.
</details>

<details><summary>What is the forgetting curve and how does spaced repetition counter it?</summary>
Ebbinghaus's curve shows memory decays exponentially over time unless reinforced. Reviewing just before/around predicted forgetting increases stability and flattens subsequent decay.
</details>

<details><summary>What does the 1PL Rasch IRT model express?</summary>
`P(correct) = 1 / (1 + exp(-(theta - b)))`, where theta is learner ability and b is item difficulty. More general models add discrimination (2PL) and guessing (3PL) parameters.
</details>

<details><summary>How is IRT used for adaptive testing?</summary>
Estimate learner ability from previous responses and select the next item with difficulty near the current ability estimate (maximum information), updating ability and uncertainty after each response.
</details>

<details><summary>What is knowledge tracing?</summary>
A model of a learner's evolving skill mastery over time. Bayesian Knowledge Tracing updates probability of mastery after each answer using learn/guess/slip parameters; deep KT uses sequence models but needs validation for bias.
</details>

<details><summary>What do the WCAG 2.2 POUR principles stand for?</summary>
Perceivable, Operable, Understandable, and Robust. Each principle has testable success criteria (A, AA, AAA) covering alternatives, contrast, keyboard use, errors, and compatibility with assistive technology.
</details>

<details><summary>What are the minimum contrast requirements in WCAG AA?</summary>
4.5:1 for normal text and 3:1 for large text (at least 18pt regular or 14pt bold), plus 3:1 for UI components and graphical objects. Text must not rely on color alone to convey meaning.
</details>

<details><summary>Why is keyboard support essential for accessibility?</summary>
Many users rely on keyboards, switch devices, or screen readers; all functionality must be operable without a pointer, focus order must be logical, and focus must be visible. Custom widgets must handle expected keys.
</details>

<details><summary>What does "no ARIA is better than bad ARIA" mean?</summary>
Incorrect roles/states can mislead screen readers, worse than using native semantic elements. Prefer native HTML controls and only add ARIA when native semantics cannot express the widget.
</details>

<details><summary>How should focus be managed in modal dialogs?</summary>
Move focus into the dialog on open, trap focus within it, make background content inert/aria-hidden, support Escape/close, and restore focus to the triggering element on close.
</details>

<details><summary>What is the difference between aria-live="polite" and "assertive"?</summary>
Polite announces updates after current speech finishes; assertive interrupts immediately and should be reserved for urgent alerts to avoid overwhelming users.
</details>

<details><summary>What should automated accessibility tests not be trusted for?</summary>
Automated tools catch some contrast/label issues but miss meaningful reading order, keyboard usability, screen-reader experience, cognitive load, captions quality, and real-world assistive tech behavior. Manual testing with users is essential.
</details>

<details><summary>What is the difference between i18n and l10n?</summary>
Internationalization is designing code/UI to support multiple locales (message extraction, locale-aware formats, bidi). Localization is adapting content/translations and locale specifics for a target market.
</details>

<details><summary>Why avoid concatenating translated sentence fragments?</summary>
Grammar, word order, plurals, and gender differ across languages; concatenation breaks agreement. Use full messages with ICU/Fluent plural/select constructs and placeholders.
</details>

<details><summary>What is pseudo-localization and why use it?</summary>
Automatically transforming strings (e.g., expanding length with brackets/accents) to reveal truncation, hardcoded strings, and layout overflow before real translations arrive.
</details>

<details><summary>What is Nielsen's visibility of system status heuristic?</summary>
The system should keep users informed about what is happening through timely feedback (loading states, progress, confirmation, live status messages) so they can build trust and predict outcomes.
</details>

<details><summary>What is the difference between formative and summative usability evaluation?</summary>
Formative evaluation happens during design to find and fix issues (interviews, paper prototypes, think-aloud). Summative evaluation happens later to measure performance against goals (task success, error rate, time, SUS).
</details>

<details><summary>What are dark patterns and why should they be avoided?</summary>
Deceptive interface designs that trick users into unintended actions (forced continuity, confirmshaming, hidden costs, roach motels). They erode trust and can violate consumer-protection and privacy laws.
</details>

<details><summary>What extra care is needed for children's interfaces?</summary>
Age-appropriate design, parental consent, minimal data collection, strong privacy defaults (COPPA/GDPR-K), no manipulative engagement loops, and clear, simple language with accessible interactions.
</details>

<details><summary>Name Rust crates for UI, accessibility, and i18n.</summary>
`dioxus`/`leptos` (web UI), `egui`/`iced` (cross-platform GUI), `ratatui` (TUI), `accesskit` (accessibility trees), `fluent`/`fluent-bundle` (localization), and `icu` crates (CLDR locale, plural, date, collation data).
</details>

<details><summary>How do you test accessibility and i18n systematically?</summary>
Run automated checks in CI, then manually test keyboard-only navigation, screen-reader flows, zoom/high contrast/reduced motion, and localized pseudo-strings with plural/gender/bidi cases.
</details>
