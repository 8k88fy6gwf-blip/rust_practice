//! Testable state machine for the study TUI: quiz/exam/pair modes, 4-level
//! self-assessment, review queue, bookmarks, streaks, timer, and export hooks.

use crate::articles::{self, Article, ARTICLE_CATEGORIES};
use crate::catalogue::{self, CatalogueProject, TIER_ORDER};
use crate::progress::{CardProgress, ProgressStore, SECS_PER_DAY};
use crate::references::{self, Reference, ReferenceCategory};
use crate::{Card, Score};
use std::collections::BTreeSet;

/// Active top-level workspace view inside the TUI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceView {
    Study,
    Projects,
    Primers,
    References,
}

/// Which screen/phase the session is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Showing the question/front side; answer hidden.
    Question,
    /// Answer revealed; awaiting self-grade (quiz/pair) or next (exam).
    Revealed,
    /// Session finished; summary screen.
    Summary,
}

/// Study mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudyMode {
    /// Solo quiz: reveal, then self-grade 1 (Again) – 4 (Easy).
    Solo,
    /// Reading/exam drill: answers shown without scoring.
    Exam,
    /// Hot-seat pair/team study: teams alternate cards; each gets graded.
    Pair,
}

impl StudyMode {
    pub fn label(self) -> &'static str {
        match self {
            StudyMode::Solo => "Quiz",
            StudyMode::Exam => "Exam",
            StudyMode::Pair => "Pair Study",
        }
    }

    pub fn is_exam(self) -> bool {
        matches!(self, StudyMode::Exam)
    }

    pub fn is_pair(self) -> bool {
        matches!(self, StudyMode::Pair)
    }
}

/// Four-level self-assessment inspired by spaced-repetition systems.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rating {
    /// Could not recall — schedule immediate review.
    Again,
    /// Recalled with difficulty — review soon.
    Hard,
    /// Recalled correctly.
    Good,
    /// Instant, confident recall.
    Easy,
}

impl Rating {
    pub const ALL: [Rating; 4] = [Rating::Again, Rating::Hard, Rating::Good, Rating::Easy];

    pub fn label(self) -> &'static str {
        match self {
            Rating::Again => "Again",
            Rating::Hard => "Hard",
            Rating::Good => "Good",
            Rating::Easy => "Easy",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Rating::Again => "couldn't recall",
            Rating::Hard => "recalled with effort",
            Rating::Good => "recalled correctly",
            Rating::Easy => "instant recall",
        }
    }

    pub fn key(self) -> char {
        match self {
            Rating::Again => '1',
            Rating::Hard => '2',
            Rating::Good => '3',
            Rating::Easy => '4',
        }
    }

    pub fn index(self) -> usize {
        match self {
            Rating::Again => 0,
            Rating::Hard => 1,
            Rating::Good => 2,
            Rating::Easy => 3,
        }
    }

    /// Whether the rating counts as a successful recall for scoring/streaks.
    pub fn is_correct(self) -> bool {
        matches!(self, Rating::Good | Rating::Easy)
    }

    /// Whether the card should be queued for a focused review pass.
    pub fn needs_review(self) -> bool {
        matches!(self, Rating::Again | Rating::Hard)
    }
}

/// User actions decoded from key events (or tests).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Reveal,
    Next,
    Rate(Rating),
    /// Backwards-compatible quick keys: Correct = Good, Wrong = Again.
    Correct,
    Wrong,
    ScrollUp,
    ScrollDown,
    PageUp,
    PageDown,
    ToggleBookmark,
    ToggleHelp,
    Cancel,
    Quit,
    Restart,
    ReviewMissed,
    RequestExport,
    /// Open/close the embedded Rust References library screen.
    ToggleReferences,
    /// Move to previous/next reference category while the library is open.
    PrevCategory,
    NextCategory,
    /// References: start editing the search filter.
    OpenReferenceSearch,
    /// References: type a character into the search filter.
    ReferenceSearchChar(char),
    ReferenceSearchBackspace,
    ReferenceSearchSubmit,
    ReferenceSearchCancel,
    ClearReferenceSearch,
    OpenReferenceDetail,
    CloseReferenceDetail,
    CopyReferenceUrl,
    /// Switch directly between top-level workspaces.
    ToggleProjects,
    TogglePrimers,
    GoStudy,
    CycleTheme,
    /// Shared browser/reader navigation.
    JumpTop,
    JumpBottom,
    OpenSearch,
    SearchChar(char),
    SearchBackspace,
    SearchSubmit,
    SearchCancel,
    ClearSearch,
    OpenDetail,
    CloseDetail,
    /// Projects Catalogue detail actions.
    CycleProjectHint,
    CopyProjectCommand,
    /// Primers / Articles reader actions.
    ToggleArticleRead,
    NextArticleMatch,
    PrevArticleMatch,
}

/// Full study-session state (UI-independent and unit-testable).
#[derive(Debug, Clone)]
pub struct QuizApp {
    base_cards: Vec<Card>,
    cards: Vec<Card>,
    index: usize,
    phase: Phase,
    mode: StudyMode,
    source_label: String,
    score: Score,
    team_scores: [Score; 2],
    active_team: usize,
    ratings: Vec<Option<Rating>>,
    rating_counts: [u32; 4],
    bookmarks: BTreeSet<usize>,
    streak: u32,
    best_streak: u32,
    elapsed_secs: u64,
    scroll: u16,
    help_visible: bool,
    quit: bool,
    status: String,
    export_requested: bool,
    is_review_session: bool,
    references_open: bool,
    references_category: usize,
    references_search_active: bool,
    references_query: String,
    references_selected: usize,
    references_detail_open: bool,
    projects_open: bool,
    projects_tier: usize,
    projects_search_active: bool,
    projects_query: String,
    projects_selected: usize,
    projects_detail_open: bool,
    projects_hint_level: usize,
    projects_scroll: u16,
    submitted_projects: BTreeSet<String>,
    primers_open: bool,
    primers_category: usize,
    primers_search_active: bool,
    primers_query: String,
    primers_selected: usize,
    primers_reader_open: bool,
    primers_scroll: u16,
    cycle_theme_requested: bool,
    progress: ProgressStore,
    progress_dirty: bool,
    now_unix: u64,
    copy_request: Option<String>,
}

impl QuizApp {
    /// Backwards-compatible constructor: `exam = true` creates an exam session.
    pub fn new(cards: Vec<Card>, exam: bool) -> Self {
        let mode = if exam {
            StudyMode::Exam
        } else {
            StudyMode::Solo
        };
        Self::with_mode(cards, mode)
    }

    pub fn with_mode(cards: Vec<Card>, mode: StudyMode) -> Self {
        let mut app = Self {
            base_cards: cards.clone(),
            cards,
            index: 0,
            phase: Phase::Question,
            mode,
            source_label: "all".to_string(),
            score: Score::default(),
            team_scores: [Score::default(), Score::default()],
            active_team: 0,
            ratings: Vec::new(),
            rating_counts: [0; 4],
            bookmarks: BTreeSet::new(),
            streak: 0,
            best_streak: 0,
            elapsed_secs: 0,
            scroll: 0,
            help_visible: false,
            quit: false,
            status: String::new(),
            export_requested: false,
            is_review_session: false,
            references_open: false,
            references_category: 0,
            references_search_active: false,
            references_query: String::new(),
            references_selected: 0,
            references_detail_open: false,
            projects_open: false,
            projects_tier: 0,
            projects_search_active: false,
            projects_query: String::new(),
            projects_selected: 0,
            projects_detail_open: false,
            projects_hint_level: 0,
            projects_scroll: 0,
            submitted_projects: BTreeSet::new(),
            primers_open: false,
            primers_category: 0,
            primers_search_active: false,
            primers_query: String::new(),
            primers_selected: 0,
            primers_reader_open: false,
            primers_scroll: 0,
            cycle_theme_requested: false,
            progress: ProgressStore::new(),
            progress_dirty: false,
            now_unix: 0,
            copy_request: None,
        };
        app.reset_round_state();
        app
    }

    fn reset_round_state(&mut self) {
        self.index = 0;
        self.phase = if self.cards.is_empty() {
            Phase::Summary
        } else {
            Phase::Question
        };
        self.score = Score::default();
        self.team_scores = [Score::default(), Score::default()];
        self.active_team = 0;
        self.ratings = vec![None; self.cards.len()];
        self.rating_counts = [0; 4];
        self.bookmarks.clear();
        self.streak = 0;
        self.best_streak = 0;
        self.scroll = 0;
    }

    pub fn cards(&self) -> &[Card] {
        &self.cards
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn mode(&self) -> StudyMode {
        self.mode
    }

    pub fn is_exam(&self) -> bool {
        self.mode.is_exam()
    }

    pub fn is_pair(&self) -> bool {
        self.mode.is_pair()
    }

    pub fn source_label(&self) -> &str {
        &self.source_label
    }

    pub fn set_source_label(&mut self, label: impl Into<String>) {
        self.source_label = label.into();
    }

    pub fn score(&self) -> &Score {
        &self.score
    }

    pub fn team_scores(&self) -> &[Score; 2] {
        &self.team_scores
    }

    pub fn active_team(&self) -> usize {
        self.active_team
    }

    pub fn active_team_name(&self) -> &'static str {
        if self.active_team == 0 {
            "Team A"
        } else {
            "Team B"
        }
    }

    pub fn ratings(&self) -> &[Option<Rating>] {
        &self.ratings
    }

    pub fn rating_counts(&self) -> [u32; 4] {
        self.rating_counts
    }

    pub fn is_bookmarked(&self, index: usize) -> bool {
        self.bookmarks.contains(&index)
    }

    pub fn bookmark_count(&self) -> usize {
        self.bookmarks.len()
    }

    pub fn bookmarked_indices(&self) -> Vec<usize> {
        self.bookmarks.iter().copied().collect()
    }

    pub fn is_review_session(&self) -> bool {
        self.is_review_session
    }

    pub fn streak(&self) -> u32 {
        self.streak
    }

    pub fn best_streak(&self) -> u32 {
        self.best_streak
    }

    pub fn elapsed_secs(&self) -> u64 {
        self.elapsed_secs
    }

    pub fn set_elapsed(&mut self, secs: u64) {
        self.elapsed_secs = secs;
    }

    pub fn elapsed_formatted(&self) -> String {
        let m = self.elapsed_secs / 60;
        let s = self.elapsed_secs % 60;
        format!("{m:02}:{s:02}")
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn set_status(&mut self, status: impl Into<String>) {
        self.status = status.into();
    }

    pub fn take_export_request(&mut self) -> bool {
        let req = self.export_requested;
        self.export_requested = false;
        req
    }

    pub fn references_open(&self) -> bool {
        self.references_open
    }

    pub fn references_category(&self) -> usize {
        self.references_category
    }

    pub fn references_search_active(&self) -> bool {
        self.references_search_active
    }

    pub fn references_query(&self) -> &str {
        &self.references_query
    }

    pub fn references_selected(&self) -> usize {
        self.references_selected
    }

    pub fn references_detail_open(&self) -> bool {
        self.references_detail_open
    }

    pub fn active_view(&self) -> WorkspaceView {
        if self.projects_open {
            WorkspaceView::Projects
        } else if self.primers_open {
            WorkspaceView::Primers
        } else if self.references_open {
            WorkspaceView::References
        } else {
            WorkspaceView::Study
        }
    }

    pub fn take_cycle_theme_request(&mut self) -> bool {
        let req = self.cycle_theme_requested;
        self.cycle_theme_requested = false;
        req
    }

    // ---- 200-Project Master Catalogue state & accessors -------------------------

    pub fn projects_open(&self) -> bool {
        self.projects_open
    }

    pub fn projects_tier(&self) -> usize {
        self.projects_tier
    }

    pub fn projects_tier_key(&self) -> &'static str {
        TIER_ORDER.get(self.projects_tier).copied().unwrap_or("all")
    }

    pub fn projects_search_active(&self) -> bool {
        self.projects_search_active
    }

    pub fn projects_query(&self) -> &str {
        &self.projects_query
    }

    pub fn projects_selected(&self) -> usize {
        self.projects_selected
    }

    pub fn projects_detail_open(&self) -> bool {
        self.projects_detail_open
    }

    pub fn projects_hint_level(&self) -> usize {
        self.projects_hint_level
    }

    pub fn projects_scroll(&self) -> u16 {
        self.projects_scroll
    }

    pub fn set_submitted_projects(&mut self, submitted: BTreeSet<String>) {
        self.submitted_projects = submitted;
    }

    pub fn is_project_submitted(&self, id: &str) -> bool {
        self.submitted_projects.contains(id)
    }

    pub fn submitted_projects_count(&self) -> usize {
        self.submitted_projects.len()
    }

    pub fn projects_visible(&self) -> Vec<&'static CatalogueProject> {
        catalogue::filter_projects(self.projects_tier_key(), &self.projects_query)
    }

    pub fn projects_selected_entry(&self) -> Option<&'static CatalogueProject> {
        self.projects_visible().get(self.projects_selected).copied()
    }

    fn clamp_projects_selection(&mut self) {
        let len = self.projects_visible().len();
        self.projects_selected = if len == 0 {
            0
        } else {
            self.projects_selected.min(len - 1)
        };
    }

    fn move_project_selection(&mut self, delta: isize) {
        let len = self.projects_visible().len();
        if len == 0 {
            self.projects_selected = 0;
            return;
        }
        let cur = self.projects_selected.min(len - 1) as isize;
        self.projects_selected = (cur + delta).clamp(0, len as isize - 1) as usize;
    }

    fn step_project_tier(&mut self, forward: bool) {
        let count = TIER_ORDER.len();
        self.projects_tier = if forward {
            (self.projects_tier + 1) % count
        } else {
            (self.projects_tier + count - 1) % count
        };
        self.projects_selected = 0;
        self.projects_detail_open = false;
        self.projects_hint_level = 0;
        self.projects_scroll = 0;
    }

    fn open_projects(&mut self) {
        self.projects_open = true;
        self.primers_open = false;
        self.references_open = false;
        self.projects_detail_open = false;
        self.projects_search_active = false;
        self.projects_hint_level = 0;
        self.projects_scroll = 0;
        self.clamp_projects_selection();
    }

    fn close_projects(&mut self) {
        self.projects_open = false;
        self.projects_detail_open = false;
        self.projects_search_active = false;
        self.projects_hint_level = 0;
        self.projects_scroll = 0;
    }

    // ---- Articles & Primers reader state & accessors ----------------------------

    pub fn primers_open(&self) -> bool {
        self.primers_open
    }

    pub fn primers_category(&self) -> usize {
        self.primers_category
    }

    pub fn primers_category_key(&self) -> &'static str {
        ARTICLE_CATEGORIES
            .get(self.primers_category)
            .copied()
            .unwrap_or("all")
    }

    pub fn primers_search_active(&self) -> bool {
        self.primers_search_active
    }

    pub fn primers_query(&self) -> &str {
        &self.primers_query
    }

    pub fn primers_selected(&self) -> usize {
        self.primers_selected
    }

    pub fn primers_reader_open(&self) -> bool {
        self.primers_reader_open
    }

    pub fn primers_scroll(&self) -> u16 {
        self.primers_scroll
    }

    pub fn primers_visible(&self) -> Vec<&'static Article> {
        articles::filter_articles(self.primers_category_key(), &self.primers_query)
    }

    pub fn primers_selected_entry(&self) -> Option<&'static Article> {
        self.primers_visible().get(self.primers_selected).copied()
    }

    pub fn read_article_count(&self) -> usize {
        self.progress.read_article_count()
    }

    pub fn is_article_read(&self, id: &str) -> bool {
        self.progress.is_article_read(id)
    }

    fn clamp_primers_selection(&mut self) {
        let len = self.primers_visible().len();
        self.primers_selected = if len == 0 {
            0
        } else {
            self.primers_selected.min(len - 1)
        };
    }

    fn move_primer_selection(&mut self, delta: isize) {
        let len = self.primers_visible().len();
        if len == 0 {
            self.primers_selected = 0;
            return;
        }
        let cur = self.primers_selected.min(len - 1) as isize;
        self.primers_selected = (cur + delta).clamp(0, len as isize - 1) as usize;
    }

    fn step_primer_category(&mut self, forward: bool) {
        let count = ARTICLE_CATEGORIES.len();
        self.primers_category = if forward {
            (self.primers_category + 1) % count
        } else {
            (self.primers_category + count - 1) % count
        };
        self.primers_selected = 0;
        self.primers_reader_open = false;
        self.primers_scroll = 0;
    }

    fn open_primers(&mut self) {
        self.primers_open = true;
        self.projects_open = false;
        self.references_open = false;
        self.primers_reader_open = false;
        self.primers_search_active = false;
        self.primers_scroll = 0;
        self.clamp_primers_selection();
    }

    fn close_primers(&mut self) {
        self.primers_open = false;
        self.primers_reader_open = false;
        self.primers_search_active = false;
        self.primers_scroll = 0;
    }

    fn close_all_overlays(&mut self) {
        self.close_projects();
        self.close_primers();
        self.close_references();
    }

    /// Entries visible in the Library right pane: filtered across all categories
    /// when a query is active, otherwise the active category's entries.
    pub fn references_visible(&self) -> Vec<(&'static ReferenceCategory, &'static Reference)> {
        let cats = references::categories();
        if cats.is_empty() {
            return Vec::new();
        }
        let query = self.references_query.trim().to_lowercase();
        if query.is_empty() {
            let idx = self.references_category.min(cats.len() - 1);
            let cat = &cats[idx];
            cat.entries.iter().map(move |e| (cat, e)).collect()
        } else {
            let mut out = Vec::new();
            for cat in cats {
                let cat_match = cat.title.to_lowercase().contains(&query);
                for entry in &cat.entries {
                    let hit = cat_match
                        || entry.title.to_lowercase().contains(&query)
                        || entry.url.to_lowercase().contains(&query)
                        || entry.description.to_lowercase().contains(&query);
                    if hit {
                        out.push((cat, entry));
                    }
                }
            }
            out
        }
    }

    pub fn references_list_len(&self) -> usize {
        self.references_visible().len()
    }

    pub fn references_selected_entry(
        &self,
    ) -> Option<(&'static ReferenceCategory, &'static Reference)> {
        self.references_visible()
            .get(self.references_selected)
            .copied()
    }

    pub fn take_copy_request(&mut self) -> Option<String> {
        self.copy_request.take()
    }

    fn clamp_references_selection(&mut self) {
        let len = self.references_list_len();
        self.references_selected = if len == 0 {
            0
        } else {
            self.references_selected.min(len - 1)
        };
    }

    fn move_reference_selection(&mut self, delta: isize) {
        let len = self.references_list_len();
        if len == 0 {
            self.references_selected = 0;
            return;
        }
        let current = self.references_selected.min(len - 1) as isize;
        self.references_selected = (current + delta).clamp(0, len as isize - 1) as usize;
    }

    fn clear_reference_filter(&mut self) {
        self.references_query.clear();
        self.references_search_active = false;
        self.references_selected = 0;
    }

    fn close_references(&mut self) {
        self.references_open = false;
        self.references_detail_open = false;
        self.references_search_active = false;
        self.references_selected = 0;
    }

    fn step_reference_category(&mut self, forward: bool) {
        let count = references::categories().len();
        if count == 0 {
            return;
        }
        let idx = self.references_category.min(count - 1);
        self.references_category = if forward {
            (idx + 1) % count
        } else {
            (idx + count - 1) % count
        };
        self.clear_reference_filter();
    }

    pub fn progress(&self) -> &ProgressStore {
        &self.progress
    }

    pub fn set_progress(&mut self, progress: ProgressStore) {
        self.progress = progress;
        self.progress_dirty = false;
    }

    pub fn take_progress_dirty(&mut self) -> bool {
        let dirty = self.progress_dirty;
        self.progress_dirty = false;
        dirty
    }

    pub fn set_now_unix(&mut self, secs: u64) {
        self.now_unix = secs;
    }

    pub fn now_unix(&self) -> u64 {
        self.now_unix
    }

    pub fn current_progress(&self) -> Option<&CardProgress> {
        let key = ProgressStore::key_for_card(self.current()?);
        self.progress.get(&key)
    }

    /// Days until the current card is next due if graded `rating` now.
    pub fn preview_next_days(&self, rating: Rating) -> u32 {
        match self.current() {
            Some(card) => self
                .progress
                .preview_days(&ProgressStore::key_for_card(card), rating),
            None => 0,
        }
    }

    pub fn current_due_label(&self) -> String {
        match self.current_progress() {
            None => "new card".to_string(),
            Some(p) if p.seen > 0 && p.due_unix <= self.now_unix => "due now".to_string(),
            Some(p) => {
                let remaining = p.due_unix.saturating_sub(self.now_unix);
                let days = remaining.div_ceil(SECS_PER_DAY).max(1);
                format!("due in {days}d")
            }
        }
    }

    /// Compact spaced-repetition history line for the current card.
    pub fn current_progress_summary(&self) -> String {
        match self.current_progress() {
            None => "New card — no review history yet".to_string(),
            Some(p) => format!(
                "Seen {}× · {:.0}% recall · {} · {}",
                p.seen,
                p.accuracy() * 100.0,
                self.current_due_label(),
                p.last_rating
                    .as_deref()
                    .map(|r| format!("last {r}"))
                    .unwrap_or_default()
            ),
        }
    }

    pub fn scroll(&self) -> u16 {
        self.scroll
    }

    pub fn help_visible(&self) -> bool {
        self.help_visible
    }

    pub fn should_quit(&self) -> bool {
        self.quit
    }

    pub fn current(&self) -> Option<&Card> {
        self.cards.get(self.index)
    }

    /// Summary of ratings per source bank: `(source, correct, total)` sorted by source.
    pub fn per_source_stats(&self) -> Vec<(String, u32, u32)> {
        use std::collections::BTreeMap;
        let mut map: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        for (i, card) in self.cards.iter().enumerate() {
            if let Some(Some(rating)) = self.ratings.get(i) {
                let entry = map.entry(card.source.clone()).or_insert((0, 0));
                entry.1 += 1;
                if rating.is_correct() {
                    entry.0 += 1;
                }
            }
        }
        map.into_iter()
            .map(|(source, (correct, total))| (source, correct, total))
            .collect()
    }

    /// Indices rated Again/Hard or bookmarked — the focused review set.
    pub fn review_indices(&self) -> Vec<usize> {
        (0..self.cards.len())
            .filter(|&i| {
                self.ratings
                    .get(i)
                    .and_then(|r| *r)
                    .map(Rating::needs_review)
                    .unwrap_or(false)
                    || self.bookmarks.contains(&i)
            })
            .collect()
    }

    pub fn review_count(&self) -> usize {
        self.review_indices().len()
    }

    /// Indices whose rating was Again/Hard (not correct recall).
    pub fn missed_indices(&self) -> Vec<usize> {
        (0..self.cards.len())
            .filter(|&i| {
                self.ratings
                    .get(i)
                    .and_then(|r| *r)
                    .map(|r| !r.is_correct())
                    .unwrap_or(false)
            })
            .collect()
    }

    /// Result of a two-team session: `Some(0)` Team A wins, `Some(1)` Team B wins,
    /// `None` for tie (or non-pair mode).
    pub fn pair_winner(&self) -> Option<usize> {
        if !self.mode.is_pair() {
            return None;
        }
        let a = self.team_scores[0].correct;
        let b = self.team_scores[1].correct;
        if a > b {
            Some(0)
        } else if b > a {
            Some(1)
        } else {
            None
        }
    }

    /// Completed fraction in `[0, 1]` (graded/handled cards / total).
    pub fn progress_ratio(&self) -> f64 {
        if self.cards.is_empty() || self.phase == Phase::Summary {
            1.0
        } else {
            self.index as f64 / self.cards.len() as f64
        }
    }

    /// Position-based progress in `[0, 1]` for UI gauges: current card / total
    /// (so card 1 of 3 displays 33%, and Summary displays 100%).
    pub fn position_ratio(&self) -> f64 {
        if self.cards.is_empty() || self.phase == Phase::Summary {
            1.0
        } else {
            (self.index + 1) as f64 / self.cards.len() as f64
        }
    }

    /// Number of cards fully handled so far (graded in quiz/pair; revealed/advanced in exam).
    pub fn completed_count(&self) -> usize {
        match self.phase {
            Phase::Summary => self.cards.len(),
            _ => self.index,
        }
    }

    /// Apply a decoded action to the state machine.
    pub fn apply(&mut self, action: Action) {
        // Transient status messages last until the next user action.
        self.status.clear();
        if self.help_visible {
            match action {
                Action::Quit => self.quit = true,
                Action::CycleTheme => self.cycle_theme_requested = true,
                Action::ToggleHelp | Action::Cancel | Action::Reveal | Action::Next => {
                    self.help_visible = false;
                }
                _ => {}
            }
            return;
        }
        if matches!(action, Action::CycleTheme) {
            self.cycle_theme_requested = true;
            return;
        }
        if matches!(action, Action::GoStudy) {
            self.close_all_overlays();
            return;
        }
        if self.projects_open {
            self.apply_projects(action);
            return;
        }
        if self.primers_open {
            self.apply_primers(action);
            return;
        }
        if matches!(action, Action::ToggleProjects) {
            self.open_projects();
            return;
        }
        if matches!(action, Action::TogglePrimers) {
            self.open_primers();
            return;
        }
        if self.references_open {
            if self.references_search_active {
                match action {
                    Action::ReferenceSearchChar(c) => {
                        self.references_query.push(c);
                        self.references_selected = 0;
                    }
                    Action::ReferenceSearchBackspace => {
                        self.references_query.pop();
                        self.references_selected = 0;
                    }
                    Action::ReferenceSearchSubmit => {
                        self.references_search_active = false;
                        self.clamp_references_selection();
                    }
                    Action::ReferenceSearchCancel | Action::Cancel => {
                        self.clear_reference_filter();
                    }
                    Action::ClearReferenceSearch => {
                        self.references_query.clear();
                        self.references_selected = 0;
                    }
                    Action::ToggleReferences => self.close_references(),
                    Action::ToggleHelp => self.help_visible = true,
                    Action::Quit => self.quit = true,
                    _ => {}
                }
                return;
            }
            if self.references_detail_open {
                match action {
                    Action::CopyReferenceUrl => {
                        if let Some((_, entry)) = self.references_selected_entry() {
                            self.copy_request = Some(entry.url.clone());
                            self.status = "URL copied to clipboard (OSC 52)".to_string();
                        }
                    }
                    Action::CloseReferenceDetail
                    | Action::Cancel
                    | Action::Reveal
                    | Action::Next => {
                        self.references_detail_open = false;
                    }
                    Action::ToggleReferences => self.close_references(),
                    Action::ToggleHelp => self.help_visible = true,
                    Action::Quit => self.quit = true,
                    _ => {}
                }
                return;
            }
            match action {
                Action::ToggleReferences => self.close_references(),
                Action::Cancel => {
                    if self.references_query.is_empty() {
                        self.close_references();
                    } else {
                        self.clear_reference_filter();
                    }
                }
                Action::OpenReferenceSearch => {
                    self.references_detail_open = false;
                    self.references_search_active = true;
                }
                Action::ClearReferenceSearch => self.clear_reference_filter(),
                Action::OpenReferenceDetail => {
                    if self.references_selected_entry().is_some() {
                        self.references_detail_open = true;
                    }
                }
                Action::PrevCategory => self.step_reference_category(false),
                Action::NextCategory => self.step_reference_category(true),
                Action::ScrollUp => self.move_reference_selection(-1),
                Action::ScrollDown => self.move_reference_selection(1),
                Action::PageUp => self.move_reference_selection(-8),
                Action::PageDown => self.move_reference_selection(8),
                Action::ToggleHelp => self.help_visible = true,
                Action::Quit => self.quit = true,
                _ => {}
            }
            return;
        }
        if matches!(action, Action::ToggleReferences) {
            self.references_open = true;
            self.projects_open = false;
            self.primers_open = false;
            self.references_detail_open = false;
            self.references_search_active = false;
            self.references_query.clear();
            self.references_selected = 0;
            return;
        }
        if self.cards.is_empty() {
            match action {
                Action::Quit => self.quit = true,
                Action::RequestExport => self.export_requested = true,
                _ => {}
            }
            return;
        }
        match action {
            Action::ToggleHelp => self.help_visible = true,
            Action::Quit => self.quit = true,
            Action::ScrollUp => self.scroll = self.scroll.saturating_sub(1),
            Action::ScrollDown => {
                self.scroll = self.scroll.saturating_add(1).min(self.max_scroll())
            }
            Action::PageUp => self.scroll = self.scroll.saturating_sub(8),
            Action::PageDown => self.scroll = self.scroll.saturating_add(8).min(self.max_scroll()),
            Action::ToggleBookmark => {
                if self.phase != Phase::Summary {
                    let idx = self.index;
                    if self.bookmarks.remove(&idx) {
                        self.status = "Bookmark removed".to_string();
                    } else {
                        self.bookmarks.insert(idx);
                        self.status = "Bookmarked for review".to_string();
                    }
                }
            }
            Action::Restart => self.restart_all(),
            Action::ReviewMissed => self.start_review(),
            Action::RequestExport => self.export_requested = true,
            Action::Reveal | Action::Next => match self.phase {
                Phase::Question => {
                    self.phase = Phase::Revealed;
                    self.scroll = 0;
                }
                Phase::Revealed if self.mode.is_exam() => self.advance(),
                _ => {}
            },
            Action::Rate(rating) => {
                if self.phase == Phase::Revealed && !self.mode.is_exam() {
                    self.rate(rating);
                }
            }
            Action::Correct => {
                if self.phase == Phase::Revealed && !self.mode.is_exam() {
                    self.rate(Rating::Good);
                }
            }
            Action::Wrong => {
                if self.phase == Phase::Revealed && !self.mode.is_exam() {
                    self.rate(Rating::Again);
                }
            }
            Action::Cancel
            | Action::ToggleReferences
            | Action::ToggleProjects
            | Action::TogglePrimers
            | Action::GoStudy
            | Action::CycleTheme
            | Action::JumpTop
            | Action::JumpBottom
            | Action::OpenSearch
            | Action::SearchChar(_)
            | Action::SearchBackspace
            | Action::SearchSubmit
            | Action::SearchCancel
            | Action::ClearSearch
            | Action::OpenDetail
            | Action::CloseDetail
            | Action::CycleProjectHint
            | Action::CopyProjectCommand
            | Action::ToggleArticleRead
            | Action::NextArticleMatch
            | Action::PrevArticleMatch
            | Action::PrevCategory
            | Action::NextCategory
            | Action::OpenReferenceSearch
            | Action::ReferenceSearchChar(_)
            | Action::ReferenceSearchBackspace
            | Action::ReferenceSearchSubmit
            | Action::ReferenceSearchCancel
            | Action::ClearReferenceSearch
            | Action::OpenReferenceDetail
            | Action::CloseReferenceDetail
            | Action::CopyReferenceUrl => {}
        }
    }

    fn apply_projects(&mut self, action: Action) {
        if self.projects_search_active {
            match action {
                Action::SearchChar(c) => {
                    self.projects_query.push(c);
                    self.projects_selected = 0;
                }
                Action::SearchBackspace => {
                    self.projects_query.pop();
                    self.projects_selected = 0;
                }
                Action::SearchSubmit => {
                    self.projects_search_active = false;
                    self.clamp_projects_selection();
                }
                Action::SearchCancel | Action::Cancel => {
                    self.projects_query.clear();
                    self.projects_search_active = false;
                    self.projects_selected = 0;
                }
                Action::ClearSearch => {
                    self.projects_query.clear();
                    self.projects_selected = 0;
                }
                Action::ToggleProjects => self.close_projects(),
                Action::TogglePrimers => self.open_primers(),
                Action::ToggleReferences => {
                    self.close_projects();
                    self.references_open = true;
                }
                Action::ToggleHelp => self.help_visible = true,
                Action::Quit => self.quit = true,
                _ => {}
            }
            return;
        }
        if self.projects_detail_open {
            match action {
                Action::CloseDetail | Action::Cancel | Action::GoStudy => {
                    if matches!(action, Action::GoStudy) {
                        self.close_projects();
                    } else {
                        self.projects_detail_open = false;
                        self.projects_scroll = 0;
                    }
                }
                Action::ToggleProjects => self.close_projects(),
                Action::TogglePrimers => self.open_primers(),
                Action::ToggleReferences => {
                    self.close_projects();
                    self.references_open = true;
                }
                Action::CycleProjectHint => {
                    self.projects_hint_level = (self.projects_hint_level + 1) % 4;
                    let msg = if self.projects_hint_level == 0 {
                        "Hints hidden".to_string()
                    } else {
                        format!("Showing Hint {}/3", self.projects_hint_level)
                    };
                    self.status = msg;
                }
                Action::CopyProjectCommand => {
                    if let Some(p) = self.projects_selected_entry() {
                        let cmd = p.grader_init_cmd();
                        self.copy_request = Some(cmd.clone());
                        self.status = format!("Copied: {cmd}");
                    }
                }
                Action::ScrollUp => self.projects_scroll = self.projects_scroll.saturating_sub(1),
                Action::ScrollDown => self.projects_scroll = self.projects_scroll.saturating_add(1),
                Action::PageUp => self.projects_scroll = self.projects_scroll.saturating_sub(10),
                Action::PageDown => self.projects_scroll = self.projects_scroll.saturating_add(10),
                Action::JumpTop => self.projects_scroll = 0,
                Action::JumpBottom => self.projects_scroll = 500,
                Action::ToggleHelp => self.help_visible = true,
                Action::Quit => self.quit = true,
                _ => {}
            }
            return;
        }
        match action {
            Action::ToggleProjects => self.close_projects(),
            Action::TogglePrimers => self.open_primers(),
            Action::ToggleReferences => {
                self.close_projects();
                self.references_open = true;
            }
            Action::Cancel => {
                if self.projects_query.is_empty() {
                    self.close_projects();
                } else {
                    self.projects_query.clear();
                    self.projects_selected = 0;
                }
            }
            Action::OpenSearch => self.projects_search_active = true,
            Action::ClearSearch => {
                self.projects_query.clear();
                self.projects_selected = 0;
            }
            Action::OpenDetail | Action::Reveal => {
                if self.projects_selected_entry().is_some() {
                    self.projects_detail_open = true;
                    self.projects_hint_level = 0;
                    self.projects_scroll = 0;
                }
            }
            Action::PrevCategory => self.step_project_tier(false),
            Action::NextCategory => self.step_project_tier(true),
            Action::ScrollUp => self.move_project_selection(-1),
            Action::ScrollDown => self.move_project_selection(1),
            Action::PageUp => self.move_project_selection(-10),
            Action::PageDown => self.move_project_selection(10),
            Action::JumpTop => self.projects_selected = 0,
            Action::JumpBottom => {
                let len = self.projects_visible().len();
                self.projects_selected = len.saturating_sub(1);
            }
            Action::ToggleHelp => self.help_visible = true,
            Action::Quit => self.quit = true,
            _ => {}
        }
    }

    fn apply_primers(&mut self, action: Action) {
        if self.primers_search_active {
            match action {
                Action::SearchChar(c) => {
                    self.primers_query.push(c);
                    self.primers_selected = 0;
                }
                Action::SearchBackspace => {
                    self.primers_query.pop();
                    self.primers_selected = 0;
                }
                Action::SearchSubmit => {
                    self.primers_search_active = false;
                    self.clamp_primers_selection();
                }
                Action::SearchCancel | Action::Cancel => {
                    self.primers_query.clear();
                    self.primers_search_active = false;
                    self.primers_selected = 0;
                }
                Action::ClearSearch => {
                    self.primers_query.clear();
                    self.primers_selected = 0;
                }
                Action::TogglePrimers => self.close_primers(),
                Action::ToggleProjects => self.open_projects(),
                Action::ToggleReferences => {
                    self.close_primers();
                    self.references_open = true;
                }
                Action::ToggleHelp => self.help_visible = true,
                Action::Quit => self.quit = true,
                _ => {}
            }
            return;
        }
        if self.primers_reader_open {
            match action {
                Action::CloseDetail | Action::Cancel => {
                    self.primers_reader_open = false;
                    self.primers_scroll = 0;
                }
                Action::TogglePrimers => self.close_primers(),
                Action::ToggleProjects => self.open_projects(),
                Action::ToggleReferences => {
                    self.close_primers();
                    self.references_open = true;
                }
                Action::ToggleArticleRead => {
                    if let Some(a) = self.primers_selected_entry() {
                        let now_read = self.progress.toggle_article_read(a.id);
                        self.progress_dirty = true;
                        self.status = if now_read {
                            format!("Marked read: {}", a.title)
                        } else {
                            format!("Marked unread: {}", a.title)
                        };
                    }
                }
                Action::NextArticleMatch | Action::PrevArticleMatch => {
                    if let Some(a) = self.primers_selected_entry() {
                        let q = self.primers_query.trim().to_ascii_lowercase();
                        let lines = articles::find_match_lines(a, &q);
                        if lines.is_empty() {
                            self.status = "No active search query (press / in list)".to_string();
                        } else {
                            let cur = self.primers_scroll as usize;
                            let target = if matches!(action, Action::NextArticleMatch) {
                                lines.iter().copied().find(|&l| l > cur).unwrap_or(lines[0])
                            } else {
                                lines
                                    .iter()
                                    .copied()
                                    .rev()
                                    .find(|&l| l < cur)
                                    .unwrap_or(*lines.last().unwrap_or(&0))
                            };
                            self.primers_scroll = target.min(u16::MAX as usize) as u16;
                            self.status = format!("Match at line {}", target + 1);
                        }
                    }
                }
                Action::ScrollUp => self.primers_scroll = self.primers_scroll.saturating_sub(1),
                Action::ScrollDown => self.primers_scroll = self.primers_scroll.saturating_add(1),
                Action::PageUp => self.primers_scroll = self.primers_scroll.saturating_sub(12),
                Action::PageDown => self.primers_scroll = self.primers_scroll.saturating_add(12),
                Action::JumpTop => self.primers_scroll = 0,
                Action::JumpBottom => {
                    let max = self
                        .primers_selected_entry()
                        .map(|a| a.line_count().min(u16::MAX as usize) as u16)
                        .unwrap_or(0);
                    self.primers_scroll = max;
                }
                Action::ToggleHelp => self.help_visible = true,
                Action::Quit => self.quit = true,
                _ => {}
            }
            return;
        }
        match action {
            Action::TogglePrimers => self.close_primers(),
            Action::ToggleProjects => self.open_projects(),
            Action::ToggleReferences => {
                self.close_primers();
                self.references_open = true;
            }
            Action::Cancel => {
                if self.primers_query.is_empty() {
                    self.close_primers();
                } else {
                    self.primers_query.clear();
                    self.primers_selected = 0;
                }
            }
            Action::OpenSearch => self.primers_search_active = true,
            Action::ClearSearch => {
                self.primers_query.clear();
                self.primers_selected = 0;
            }
            Action::OpenDetail | Action::Reveal => {
                if self.primers_selected_entry().is_some() {
                    self.primers_reader_open = true;
                    self.primers_scroll = 0;
                }
            }
            Action::ToggleArticleRead => {
                if let Some(a) = self.primers_selected_entry() {
                    let now_read = self.progress.toggle_article_read(a.id);
                    self.progress_dirty = true;
                    self.status = if now_read {
                        format!("Marked read: {}", a.title)
                    } else {
                        format!("Marked unread: {}", a.title)
                    };
                }
            }
            Action::PrevCategory => self.step_primer_category(false),
            Action::NextCategory => self.step_primer_category(true),
            Action::ScrollUp => self.move_primer_selection(-1),
            Action::ScrollDown => self.move_primer_selection(1),
            Action::PageUp => self.move_primer_selection(-8),
            Action::PageDown => self.move_primer_selection(8),
            Action::JumpTop => self.primers_selected = 0,
            Action::JumpBottom => {
                let len = self.primers_visible().len();
                self.primers_selected = len.saturating_sub(1);
            }
            Action::ToggleHelp => self.help_visible = true,
            Action::Quit => self.quit = true,
            _ => {}
        }
    }

    fn rate(&mut self, rating: Rating) {
        if self.index >= self.cards.len() || self.ratings[self.index].is_some() {
            return;
        }
        let Some(card) = self.cards.get(self.index).cloned() else {
            return;
        };
        let key = ProgressStore::key_for_card(&card);
        self.progress.record(&key, rating, self.now_unix);
        self.progress_dirty = true;
        self.ratings[self.index] = Some(rating);
        self.rating_counts[rating.index()] += 1;
        let correct = rating.is_correct();
        self.score.record(&card, correct);
        self.team_scores[self.active_team].record(&card, correct);
        if correct {
            self.streak = self.streak.saturating_add(1);
            self.best_streak = self.best_streak.max(self.streak);
        } else {
            self.streak = 0;
        }
        self.advance();
    }

    fn advance(&mut self) {
        if self.index + 1 < self.cards.len() {
            self.index += 1;
            self.phase = Phase::Question;
            self.scroll = 0;
            if self.mode.is_pair() {
                self.active_team = 1 - self.active_team;
            }
        } else {
            self.phase = Phase::Summary;
            self.scroll = 0;
        }
    }

    fn restart_all(&mut self) {
        self.cards = self.base_cards.clone();
        self.is_review_session = false;
        self.reset_round_state();
        self.help_visible = false;
        self.status = "Session restarted".to_string();
    }

    fn start_review(&mut self) {
        let indices = self.review_indices();
        if indices.is_empty() {
            self.status = "Nothing to review — all clear!".to_string();
            return;
        }
        let subset: Vec<Card> = indices
            .iter()
            .filter_map(|&i| self.cards.get(i).cloned())
            .collect();
        let count = subset.len();
        self.cards = subset;
        self.is_review_session = true;
        self.reset_round_state();
        self.status = format!("Reviewing {count} flagged card(s)");
    }

    /// Approximate maximum useful scroll offset for the current screen content.
    pub fn max_scroll(&self) -> u16 {
        let text_len = match self.phase {
            Phase::Question => self.current().map_or(0, |c| c.front.len()),
            Phase::Revealed => self
                .current()
                .map_or(0, |c| c.front.len() + c.back.len() + 64),
            Phase::Summary => {
                self.missed_indices()
                    .iter()
                    .filter_map(|&i| self.cards.get(i))
                    .map(|c| c.front.len() + 16)
                    .sum::<usize>()
                    + self
                        .bookmarks
                        .iter()
                        .filter_map(|&i| self.cards.get(i))
                        .map(|c| c.front.len() + 8)
                        .sum::<usize>()
                    + 180
            }
        };
        let approx_lines = text_len / 52 + 1;
        approx_lines.saturating_sub(6).min(300) as u16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cards() -> Vec<Card> {
        vec![
            Card {
                front: "Q1".into(),
                back: "A1".into(),
                source: "cards".into(),
            },
            Card {
                front: "Q2".into(),
                back: "A2".into(),
                source: "cards".into(),
            },
        ]
    }

    #[test]
    fn initial_and_reveal_flow() {
        let mut app = QuizApp::new(cards(), false);
        assert_eq!(app.phase(), Phase::Question);
        assert_eq!(app.index(), 0);
        assert_eq!(app.current().unwrap().front, "Q1");
        assert_eq!(app.progress_ratio(), 0.0);
        assert!((app.position_ratio() - 1.0 / 2.0).abs() < 1e-9);
        app.apply(Action::Rate(Rating::Good)); // ignored before reveal
        assert_eq!(app.score().total, 0);
        app.apply(Action::Reveal);
        assert_eq!(app.phase(), Phase::Revealed);
        app.apply(Action::Reveal); // ignored in quiz revealed
        assert_eq!(app.phase(), Phase::Revealed);
    }

    #[test]
    fn four_level_ratings_update_score_streak_and_counts() {
        let mut app = QuizApp::new(cards(), false);
        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Easy));
        assert_eq!(app.score().correct, 1);
        assert_eq!(app.score().total, 1);
        assert_eq!(app.rating_counts(), [0, 0, 0, 1]);
        assert_eq!(app.streak(), 1);
        assert_eq!(app.best_streak(), 1);
        assert_eq!(app.index(), 1);
        assert_eq!(app.phase(), Phase::Question);
        assert!((app.progress_ratio() - 0.5).abs() < 1e-9);

        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Hard));
        assert_eq!(app.score().correct, 1);
        assert_eq!(app.score().total, 2);
        assert_eq!(app.rating_counts(), [0, 1, 0, 1]);
        assert_eq!(app.streak(), 0);
        assert_eq!(app.best_streak(), 1);
        assert_eq!(app.phase(), Phase::Summary);
        assert_eq!(app.score().missed, vec!["Q2".to_string()]);
        assert_eq!(app.missed_indices(), vec![1]);
        assert_eq!(app.review_indices(), vec![1]);
        assert_eq!(app.per_source_stats(), vec![("cards".to_string(), 1, 2)]);
    }

    #[test]
    fn quick_correct_wrong_aliases_map_to_good_again() {
        let mut app = QuizApp::new(cards(), false);
        app.apply(Action::Reveal);
        app.apply(Action::Correct);
        app.apply(Action::Reveal);
        app.apply(Action::Wrong);
        assert_eq!(app.rating_counts(), [1, 0, 1, 0]);
        assert_eq!(app.score().missed, vec!["Q2".to_string()]);
    }

    #[test]
    fn exam_mode_advances_without_scoring() {
        let mut app = QuizApp::new(cards(), true);
        app.apply(Action::Reveal);
        assert_eq!(app.phase(), Phase::Revealed);
        app.apply(Action::Rate(Rating::Good)); // ignored in exam
        assert_eq!(app.score().total, 0);
        assert_eq!(app.phase(), Phase::Revealed);
        app.apply(Action::Next);
        assert_eq!(app.index(), 1);
        assert_eq!(app.phase(), Phase::Question);
        app.apply(Action::Reveal);
        app.apply(Action::Next);
        assert_eq!(app.phase(), Phase::Summary);
        assert_eq!(app.score().total, 0);
    }

    #[test]
    fn pair_mode_alternates_teams_and_tracks_scores() {
        let mut app = QuizApp::with_mode(cards(), StudyMode::Pair);
        assert_eq!(app.active_team(), 0);
        assert_eq!(app.active_team_name(), "Team A");
        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Good));
        assert_eq!(app.index(), 1);
        assert_eq!(app.active_team(), 1);
        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Again));
        assert_eq!(app.phase(), Phase::Summary);
        assert_eq!(app.team_scores()[0].correct, 1);
        assert_eq!(app.team_scores()[0].total, 1);
        assert_eq!(app.team_scores()[1].correct, 0);
        assert_eq!(app.team_scores()[1].total, 1);
        assert_eq!(app.pair_winner(), Some(0));
        assert_eq!(app.team_scores()[1].missed, vec!["Q2".to_string()]);
    }

    #[test]
    fn bookmarks_survive_reveal_and_feed_review_queue() {
        let mut app = QuizApp::new(cards(), false);
        app.apply(Action::ToggleBookmark);
        assert!(app.is_bookmarked(0));
        assert_eq!(app.bookmark_count(), 1);
        assert!(app.status().contains("Bookmarked"));
        assert_eq!(app.review_indices(), vec![0]);
        app.apply(Action::ScrollDown); // clears transient status
        assert!(app.status().is_empty());
        app.apply(Action::ToggleBookmark);
        assert!(!app.is_bookmarked(0));
        assert!(app.status().contains("removed"));
    }

    #[test]
    fn review_missed_builds_focused_subset_and_restart_restores_all() {
        let mut app = QuizApp::new(cards(), false);
        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Good));
        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Again));
        assert_eq!(app.phase(), Phase::Summary);

        app.apply(Action::ReviewMissed);
        assert!(app.is_review_session());
        assert_eq!(app.cards().len(), 1);
        assert_eq!(app.cards()[0].front, "Q2");
        assert_eq!(app.phase(), Phase::Question);
        assert_eq!(app.score().total, 0);
        assert!(app.status().contains("Reviewing 1"));

        // Reviewer grades the review card; then review again has nothing.
        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Good));
        assert_eq!(app.phase(), Phase::Summary);
        app.apply(Action::ReviewMissed);
        assert!(app.status().contains("Nothing to review"));

        app.apply(Action::Restart);
        assert!(!app.is_review_session());
        assert_eq!(app.cards().len(), 2);
        assert_eq!(app.phase(), Phase::Question);
        assert_eq!(app.score().total, 0);
    }

    #[test]
    fn review_includes_bookmarked_cards_even_if_graded_good() {
        let mut app = QuizApp::new(cards(), false);
        app.apply(Action::ToggleBookmark); // bookmark Q1
        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Good));
        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Good));
        assert_eq!(app.missed_indices(), Vec::<usize>::new());
        assert_eq!(app.review_indices(), vec![0]);
        app.apply(Action::ReviewMissed);
        assert_eq!(app.cards().len(), 1);
        assert_eq!(app.cards()[0].front, "Q1");
    }

    #[test]
    fn help_overlay_blocks_actions_and_closes() {
        let mut app = QuizApp::new(cards(), false);
        app.apply(Action::ToggleHelp);
        assert!(app.help_visible());
        app.apply(Action::Reveal);
        assert_eq!(app.phase(), Phase::Question);
        assert!(!app.help_visible());
        app.apply(Action::ToggleHelp);
        app.apply(Action::Cancel);
        assert!(!app.help_visible());
        app.apply(Action::ToggleHelp);
        app.apply(Action::Quit);
        assert!(app.should_quit());
    }

    #[test]
    fn scroll_is_clamped() {
        let long = vec![Card {
            front: "Q".repeat(400),
            back: "A".repeat(2400),
            source: "cards".into(),
        }];
        let mut app = QuizApp::new(long, false);
        app.apply(Action::ScrollUp);
        assert_eq!(app.scroll(), 0);
        app.apply(Action::Reveal);
        for _ in 0..2000 {
            app.apply(Action::ScrollDown);
        }
        let max = app.scroll();
        assert!(max > 0 && max <= 300, "max={max}");
        app.apply(Action::PageUp);
        assert!(app.scroll() < max);
        for _ in 0..2000 {
            app.apply(Action::PageDown);
        }
        assert_eq!(app.scroll(), max);
    }

    #[test]
    fn timer_status_and_export_flag() {
        let mut app = QuizApp::new(cards(), false);
        app.set_elapsed(125);
        assert_eq!(app.elapsed_formatted(), "02:05");
        app.set_source_label("embedded-cards");
        assert_eq!(app.source_label(), "embedded-cards");
        app.apply(Action::RequestExport);
        assert!(app.take_export_request());
        assert!(!app.take_export_request());
        app.set_status("saved");
        assert_eq!(app.status(), "saved");
    }

    #[test]
    fn references_library_open_navigate_select_and_close() {
        let mut app = QuizApp::new(cards(), false);
        app.apply(Action::ToggleReferences);
        assert!(app.references_open());
        assert_eq!(app.references_category(), 0);
        assert_eq!(app.phase(), Phase::Question); // session untouched
        assert!(app.references_list_len() >= 10);
        assert_eq!(app.references_selected(), 0);
        assert!(app.references_selected_entry().is_some());

        app.apply(Action::Reveal); // ignored while library open
        assert_eq!(app.phase(), Phase::Question);

        app.apply(Action::NextCategory);
        assert_eq!(app.references_category(), 1);
        assert_eq!(app.references_selected(), 0);
        app.apply(Action::PrevCategory);
        assert_eq!(app.references_category(), 0);
        app.apply(Action::PrevCategory);
        let last = references::categories().len() - 1;
        assert_eq!(app.references_category(), last);

        app.apply(Action::ScrollDown);
        assert_eq!(app.references_selected(), 1);
        app.apply(Action::ScrollUp);
        assert_eq!(app.references_selected(), 0);
        app.apply(Action::PageDown);
        assert_eq!(
            app.references_selected(),
            8.min(app.references_list_len() - 1)
        );
        app.apply(Action::PageUp);
        assert_eq!(app.references_selected(), 0);
        app.apply(Action::ScrollUp);
        assert_eq!(app.references_selected(), 0);

        // Detail view with copy URL request.
        app.apply(Action::OpenReferenceDetail);
        assert!(app.references_detail_open());
        let url = app.references_selected_entry().unwrap().1.url.clone();
        app.apply(Action::CopyReferenceUrl);
        assert_eq!(app.take_copy_request().as_deref(), Some(url.as_str()));
        assert!(app.status().contains("OSC 52"));
        app.apply(Action::Cancel);
        assert!(!app.references_detail_open());
        assert!(app.references_open());

        app.apply(Action::ToggleReferences);
        assert!(!app.references_open());
    }

    #[test]
    fn references_search_filters_across_categories_and_detail() {
        let mut app = QuizApp::new(cards(), false);
        app.apply(Action::ToggleReferences);
        app.apply(Action::OpenReferenceSearch);
        assert!(app.references_search_active());
        for ch in "embedded rust book".chars() {
            app.apply(Action::ReferenceSearchChar(ch));
        }
        assert_eq!(app.references_query(), "embedded rust book");
        let results = app.references_visible();
        assert!(!results.is_empty());
        assert!(results
            .iter()
            .any(|(_, e)| e.title.contains("Embedded Rust Book")));
        app.apply(Action::ReferenceSearchBackspace);
        assert_eq!(app.references_query(), "embedded rust boo");
        app.apply(Action::ReferenceSearchSubmit);
        assert!(!app.references_search_active());
        assert!(!app.references_visible().is_empty());

        // Category switch clears filter.
        app.apply(Action::NextCategory);
        assert_eq!(app.references_query(), "");
        assert_eq!(app.references_selected(), 0);

        // Editing search again, cancel clears query and exits input.
        app.apply(Action::OpenReferenceSearch);
        app.apply(Action::ReferenceSearchChar('z'));
        app.apply(Action::ReferenceSearchCancel);
        assert!(!app.references_search_active());
        assert_eq!(app.references_query(), "");
        assert!(app.references_open());
        // Esc on empty query closes library.
        app.apply(Action::Cancel);
        assert!(!app.references_open());
    }

    #[test]
    fn references_search_no_matches_and_clear() {
        let mut app = QuizApp::new(cards(), false);
        app.apply(Action::ToggleReferences);
        app.apply(Action::OpenReferenceSearch);
        for ch in "zzzz-no-such-reference".chars() {
            app.apply(Action::ReferenceSearchChar(ch));
        }
        app.apply(Action::ReferenceSearchSubmit);
        assert_eq!(app.references_list_len(), 0);
        assert!(app.references_selected_entry().is_none());
        app.apply(Action::OpenReferenceDetail);
        assert!(!app.references_detail_open());
        app.apply(Action::ClearReferenceSearch);
        assert_eq!(app.references_query(), "");
        assert!(app.references_list_len() > 0);
    }

    #[test]
    fn references_open_even_with_empty_deck_and_esc_cancels() {
        let mut app = QuizApp::new(Vec::new(), false);
        app.apply(Action::ToggleReferences);
        assert!(app.references_open());
        app.apply(Action::Cancel);
        assert!(!app.references_open());
        app.apply(Action::Quit);
        assert!(app.should_quit());
    }

    #[test]
    fn rating_updates_spaced_repetition_progress() {
        let mut app = QuizApp::new(cards(), false);
        let now = 1_000_000u64;
        app.set_now_unix(now);
        assert!(app.current_progress().is_none());
        assert_eq!(app.current_due_label(), "new card");
        assert_eq!(app.preview_next_days(Rating::Good), 3);

        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Good));
        assert!(app.take_progress_dirty());
        assert!(!app.take_progress_dirty());
        let key = ProgressStore::key_for_card(&app.cards()[0]);
        let p = app.progress().get(&key).unwrap();
        assert_eq!(p.seen, 1);
        assert_eq!(p.good, 1);
        assert_eq!(p.interval_days, 3);
        assert_eq!(p.due_unix, now + 3 * SECS_PER_DAY);

        // Second card is new; progress persists across session actions.
        assert!(app.current_progress().is_none());
        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Again));
        let p2 = app
            .progress()
            .get(&ProgressStore::key_for_card(&app.cards()[1]))
            .unwrap();
        assert_eq!(p2.again, 1);
        assert_eq!(p2.interval_days, 1);

        // Progress survives restart.
        app.apply(Action::Restart);
        assert!(app.progress().get(&key).is_some());
    }

    #[test]
    fn due_label_and_preview_follow_clock_and_history() {
        let mut app = QuizApp::new(cards(), false);
        app.set_now_unix(100);
        app.set_progress({
            let mut store = ProgressStore::new();
            let key = ProgressStore::key_for_card(&app.cards()[0]);
            store.record(&key, Rating::Good, 100); // due in 3 days
            store
        });
        assert!(app.current_due_label().contains("due in 3d"));
        assert!(app.current_progress_summary().contains("Seen 1×"));
        assert!(app.current_progress_summary().contains("last Good"));
        assert_eq!(app.preview_next_days(Rating::Easy), 10); // ceil(3 * 2.5 * 1.3)
        app.set_now_unix(100 + 3 * SECS_PER_DAY);
        assert_eq!(app.current_due_label(), "due now");
        assert_eq!(app.preview_next_days(Rating::Again), 1);
    }

    #[test]
    fn empty_cards_is_safe() {
        let mut app = QuizApp::new(Vec::new(), false);
        assert_eq!(app.phase(), Phase::Summary);
        assert!(app.current().is_none());
        app.apply(Action::Reveal);
        app.apply(Action::Rate(Rating::Good));
        app.apply(Action::RequestExport);
        assert!(app.take_export_request());
        app.apply(Action::Quit);
        assert!(app.should_quit());
    }
}
