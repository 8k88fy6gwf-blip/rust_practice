/* rust_practice Web Studio — frontend powered by the Rust WASM core. */
(() => {
  'use strict';

  const PLAYGROUND_URL = 'https://play.rust-lang.org/execute';
  const REPO_BLOB_BASE = 'https://github.com/8k88fy6gwf-blip/rust_practice/blob/master/';
  const REPO_URL = 'https://github.com/8k88fy6gwf-blip/rust_practice';

  const LS = {
    solved: 'rp_web_solved_v1',
    drafts: 'rp_web_drafts_v1',
    study: 'rp_web_study_v1',
    last: 'rp_web_last_project_v1',
    read: 'rp_web_read_v1',
    prefs: 'rp_web_prefs_v1',
    reviews: 'rp_web_reviews_v1',
    refs: 'rp_web_refs_v1',
    ledger: 'rp_web_ledger_v1',
    sitting: 'rp_web_sitting_v1',
  };
  const DAY_MS = 86400000;
  const DAILY_REVIEW_GOAL = 20;
  const SAVED_REF_CAT = '__saved__';
  const STUDY_RATINGS = ['again', 'hard', 'good', 'easy'];
  const STUDY_MODES = [
    { id: 'due', label: 'Due + new', hint: 'Cards scheduled today plus unseen cards' },
    { id: 'all', label: 'Cram all', hint: 'Every card in shuffled order' },
    { id: 'weak', label: 'Weak cards', hint: 'Again/Hard cards and lapsed cards' },
    { id: 'new', label: 'New only', hint: 'Cards you have never rated' },
  ];
  const THEMES = [
    { id: 'dark', label: 'Night Foundry', note: 'Deep navy · rust & ochre', icon: '◐', meta: '#12142b' },
    { id: 'blueprint', label: 'Blueprint', note: 'Drafting blue · cyan grid', icon: '▦', meta: '#0b2238' },
    { id: 'light', label: 'Oxide Paper', note: 'Warm paper · ink & rust', icon: '☀', meta: '#f7f3ea' },
  ];
  const SITTING_LENGTHS = [25, 40, 60];
  const ACT_LABELS = { review: 'Recall', read: 'Read', build: 'Build' };
  const PLAN_STEPS = { review: 'I', read: 'II', build: 'III' };

  const TIERS = [
    { id: 'all', short: 'All', full: 'All Tiers', count: 300 },
    { id: 'tier0', short: 'T0 · Ramp', full: 'Tier 0 — Absolute Beginner & Fluency Ramp' },
    { id: 'tier1', short: 'T1 · Found.', full: 'Tier 1 — Educational Foundations' },
    { id: 'tier2', short: 'T2 · Prod.', full: 'Tier 2 — Production Architecture & Async' },
    { id: 'tier3', short: 'T3 · Domain', full: 'Tier 3 — Interop, WASM, Data, Embedded & Security' },
    { id: 'tier4', short: 'T4 · Unsafe', full: 'Tier 4 — Advanced Systems, unsafe & Internals' },
    { id: 'tier5', short: 'T5 · Grand', full: 'Tier 5 — Grandmaster Challenges' },
    { id: 'tier_god', short: 'Tier God', full: 'Tier God — Frontier of Technology & Knowledge' },
    { id: 'lc', short: 'LeetCode', full: 'LeetCode Tier — Competitive Mastery' },
    { id: 'alg', short: 'Alg HoF', full: 'Algorithms Hall of Fame — 140 Landmarks' },
  ];

  const ARTICLE_CATS = {
    all: 'All Articles',
    foundations: 'Rust Foundations',
    'low-level': 'Low-Level Systems',
    gpu: 'GPU Kernels',
    ml: 'Frontier ML & LLM',
    deepseek: 'DeepSeek',
    ai: 'AI & LLM Crash Course',
    networking: 'Networking',
    primers: 'Core Primers',
    leetcode: 'LeetCode Deep Dives',
    puzzles: 'Puzzles & Games',
    'cs-theory': 'CS Theory & Math',
    systems: 'Systems & Crypto',
    rust: 'Rust & Perf',
    compilers: 'Compilers, Interpreters & VMs',
    os: 'Operating Systems',
    distributed: 'Distributed Systems',
    databases: 'Database Internals',
    security: 'Cryptography & Security',
    testing: 'Testing & Verification',
    finance: 'Finance & Quant',
    physics: 'Physics & Simulation',
    math: 'Mathematics & Numerics',
    bioinformatics: 'Bioinformatics',
    cloud: 'Cloud, DevOps & SRE',
    'data-engineering': 'Data Engineering',
    graphics: 'Graphics, Games & Audio',
    hardware: 'Hardware, EDA & Chips',
    aerospace: 'Aerospace & Control',
    energy: 'Energy, Climate & GIS',
    health: 'Health Informatics',
    education: 'Education, HCI & a11y',
    architecture: 'Architecture & Performance',
    pqc: 'Post-Quantum Crypto',
    'formal-methods': 'Formal Methods & PL',
    chemistry: 'Chemistry & Materials',
    economics: 'Economics & Game Theory',
    nlp: 'Linguistics, NLP & KG',
    neuroscience: 'Neuroscience & BCI',
    'law-ethics': 'Law, Ethics & Privacy',
    'operations-research': 'Operations Research',
  };

  const SOURCE_LABELS = {
    questions: 'Interview Q&A',
    cards: 'LeetCode Flashcards',
    'embedded-questions': 'Embedded Q&A',
    'embedded-cards': 'Embedded Flashcards',
    'catalogue-questions': 'Catalogue Q&A',
    'catalogue-cards': 'Catalogue Flashcards',
    'foundations-questions': 'Rust Foundations',
    'concurrency-questions': 'Concurrency & Async',
    'unsafe-questions': 'Unsafe & FFI',
    'craft-questions': 'Cargo & Project Craft',
    'low-level-questions': 'Low-Level & Systems',
    'gpu-questions': 'GPU Kernels',
    'ml-llm-questions': 'Frontier ML & LLM',
    'deepseek-questions': 'DeepSeek',
    'ai-crash-questions': 'AI & LLM Crash Course',
    'networking-questions': 'Networking Crash Course',
    'compilers-questions': 'Compilers & VMs',
    'os-questions': 'Operating Systems',
    'distributed-questions': 'Distributed Systems',
    'databases-questions': 'Database Internals',
    'security-questions': 'Cryptography & Security',
    'testing-questions': 'Testing & Verification',
    'finance-cards': 'Finance & Quantitative Systems',
    'physics-cards': 'Physics & Scientific Simulation',
    'math-cards': 'Mathematics & Numerical Computing',
    'bioinformatics-cards': 'Bioinformatics & Computational Biology',
    'cloud-devops-cards': 'Cloud, DevOps & Platform Engineering',
    'data-engineering-cards': 'Data Engineering & Analytics',
    'graphics-audio-cards': 'Graphics, Game Dev & Audio',
    'hardware-eda-cards': 'Hardware, EDA & Chip Design',
    'aerospace-control-cards': 'Aerospace, Automotive & Control',
    'energy-geospatial-cards': 'Energy, Climate & Geospatial',
    'health-informatics-cards': 'Healthcare & Health Informatics',
    'education-hci-cards': 'Education, Accessibility & HCI',
    'architecture-cards': 'Computer Architecture & Performance',
    'pqc-cards': 'Post-Quantum Cryptography',
    'formal-methods-cards': 'Formal Methods & PL Theory',
    'chemistry-cards': 'Chemistry, Materials & Molecular Computing',
    'economics-cards': 'Economics, Game Theory & Mechanism Design',
    'nlp-cards': 'Linguistics, NLP & Knowledge Systems',
    'neuroscience-cards': 'Neuroscience, Cognition & BCI',
    'law-ethics-cards': 'Law, Ethics, Privacy & Policy',
    'operations-research-cards': 'Operations Research & Supply Chain',
  };

  const DIFFICULTY_ORDER = ['foundation', 'intermediate', 'advanced', 'research'];

  const LEARNING_PATHS = [
    {
      id: 'rust-foundations',
      title: 'Rust Foundations & Interview Prep',
      tagline: 'From first principles to confident ownership and interview-ready problem solving.',
      desc: 'The core route for learning Rust from scratch: ownership and borrowing, types and traits, errors and RAII, lifetimes, async, unsafe soundness, and project craft, followed by problem-solving patterns and interview recall. Read the primers, build the tier-0 projects, then lock everything in with the foundations, concurrency, unsafe-FFI, craft and interview decks.',
      steps: [
        { kind: 'primer', id: 'rust-self-study-path' },
        { kind: 'primer', id: 'rust-first-principles' },
        { kind: 'primer', id: 'rust-types-traits' },
        { kind: 'primer', id: 'rust-errors-raii' },
        { kind: 'primer', id: 'rust-lifetimes-pointers' },
        { kind: 'project', id: '0.01' },
        { kind: 'project', id: '0.15' },
        { kind: 'deck', id: 'foundations' },
        { kind: 'primer', id: 'rust-concurrency-async' },
        { kind: 'primer', id: 'rust-unsafe-ffi' },
        { kind: 'primer', id: 'rust-project-craft' },
        { kind: 'project', id: '0.20' },
        { kind: 'deck', id: 'concurrency' },
        { kind: 'deck', id: 'unsafe-ffi' },
        { kind: 'deck', id: 'craft' },
        { kind: 'primer', id: 'rust-language-guide' },
        { kind: 'primer', id: 'primer-leetcode-patterns' },
        { kind: 'primer', id: 'lc-search-monotonic' },
        { kind: 'primer', id: 'lc-rust-patterns' },
        { kind: 'deck', id: 'interview' },
      ],
    },
    {
      id: 'systems-low-level',
      title: 'Systems & Low-Level Rust',
      tagline: 'Memory, data structures, compilers, kernels and storage engines.',
      desc: 'Go beneath the abstraction: manual memory and layout, the Rust memory model, core data structures, compilers and VMs, operating-system internals, and database storage engines. Read each primer, apply it in a systems project, then consolidate with the matching recall deck.',
      steps: [
        { kind: 'primer', id: 'rust-low-level-systems' },
        { kind: 'primer', id: 'primer-systems-concurrency' },
        { kind: 'primer', id: 'primer-data-structures' },
        { kind: 'primer', id: 'lc-ds-design' },
        { kind: 'project', id: '01' },
        { kind: 'project', id: '62' },
        { kind: 'deck', id: 'low-level' },
        { kind: 'primer', id: 'primer-compilers' },
        { kind: 'project', id: '23' },
        { kind: 'deck', id: 'compilers' },
        { kind: 'primer', id: 'primer-os' },
        { kind: 'deck', id: 'os' },
        { kind: 'primer', id: 'primer-databases' },
        { kind: 'project', id: '21' },
        { kind: 'deck', id: 'databases' },
      ],
    },
    {
      id: 'networking-distributed',
      title: 'Networking & Distributed Systems',
      tagline: 'Packets, protocols, consensus and replication.',
      desc: 'Start with wire formats, TCP/IP, routing, congestion control, DNS and QUIC, then add the theory of complexity, FLP/CAP and failure models before consensus, replication, transactions and CRDTs. Practice with an HTTP server, message broker, Raft state machine and distributed file system, then consolidate with recall decks after each stage.',
      steps: [
        { kind: 'primer', id: 'networking-crash-course' },
        { kind: 'project', id: '18' },
        { kind: 'deck', id: 'networking' },
        { kind: 'primer', id: 'primer-cs-theory' },
        { kind: 'primer', id: 'primer-distributed' },
        { kind: 'project', id: '46' },
        { kind: 'project', id: '63' },
        { kind: 'project', id: '80' },
        { kind: 'deck', id: 'distributed' },
      ],
    },
    {
      id: 'security-testing',
      title: 'Security, Reliability & Verification',
      tagline: 'Threat models, applied crypto, fuzzing and verification.',
      desc: 'Build software you can trust: threat modeling, AEAD and key exchange, constant-time code, frontier crypto and compression, then property tests, fuzzing, deterministic simulation and formal verification. Unsafe Rust and FFI soundness rounds out the safety arc, with projects and recall decks at each stage.',
      steps: [
        { kind: 'primer', id: 'primer-security' },
        { kind: 'primer', id: 'primer-crypto-frontier' },
        { kind: 'project', id: '16' },
        { kind: 'project', id: '45' },
        { kind: 'deck', id: 'security' },
        { kind: 'primer', id: 'primer-testing' },
        { kind: 'project', id: '74' },
        { kind: 'project', id: '85' },
        { kind: 'deck', id: 'testing' },
        { kind: 'primer', id: 'rust-unsafe-ffi' },
        { kind: 'deck', id: 'unsafe-ffi' },
      ],
    },
    {
      id: 'gpu-frontier-ml',
      title: 'GPU Kernels & Frontier ML',
      tagline: 'Tiling, attention and tensor frameworks in Rust.',
      desc: 'Learn the GPU execution and memory model, then apply it to tiled FlashAttention, transformers, quantization and speculative decoding. Build a FlashAttention kernel, a tensor autograd runtime and a zero-dependency LLM inference engine, consolidating each stage with the GPU, frontier-ML and DeepSeek decks.',
      steps: [
        { kind: 'primer', id: 'gpu-kernel-programming' },
        { kind: 'project', id: 'ALG-19' },
        { kind: 'deck', id: 'gpu' },
        { kind: 'primer', id: 'frontier-ml-llm' },
        { kind: 'primer', id: 'rust-ml-candle-burn' },
        { kind: 'project', id: '51' },
        { kind: 'deck', id: 'ml-llm' },
        { kind: 'primer', id: 'deepseek-innovations' },
        { kind: 'project', id: '55' },
        { kind: 'deck', id: 'deepseek' },
      ],
    },
    {
      id: 'ai-llm-deepseek',
      title: 'AI, LLMs & DeepSeek',
      tagline: 'From perceptrons to transformers and R1-style reasoning.',
      desc: 'A guided tour of modern AI: the AI and LLM crash course, the frontier transformer, attention and RLHF stack, and the DeepSeek architecture and training recipe (MLA, MoE, MTP, FP8, GRPO, R1-style reasoning). Build an autograd runtime and a distributed sparse-MoE inference fabric, then lock the material in with three recall decks.',
      steps: [
        { kind: 'primer', id: 'llm-ai-crash-course' },
        { kind: 'primer', id: 'frontier-ml-llm' },
        { kind: 'project', id: '51' },
        { kind: 'deck', id: 'ai-crash' },
        { kind: 'deck', id: 'ml-llm' },
        { kind: 'primer', id: 'deepseek-innovations' },
        { kind: 'project', id: '104' },
        { kind: 'deck', id: 'deepseek' },
      ],
    },
    {
      id: 'architecture-pqc-formal',
      title: 'Architecture, Performance, PQC & Formal Methods',
      tagline: 'Measure the machine, prove the program, future-proof the crypto.',
      desc: 'Understand pipelines, caches, profiling and Rust performance engineering with a deep CPU, memory and SIMD course, specify and verify programs with SAT/SMT, Kani, Verus and TLA+, and engineer post-quantum cryptography and constant-time code. Pair each stage with projects and a recall deck.',
      steps: [
        { kind: 'primer', id: 'primer-architecture' },
        { kind: 'primer', id: 'perf-optimizations' },
        { kind: 'project', id: 'ALG-97' },
        { kind: 'project', id: 'ALG-98' },
        { kind: 'deck', id: 'architecture' },
        { kind: 'primer', id: 'primer-formal-methods' },
        { kind: 'project', id: 'ALG-96' },
        { kind: 'deck', id: 'formal-methods' },
        { kind: 'primer', id: 'primer-pqc' },
        { kind: 'project', id: 'ALG-84' },
        { kind: 'project', id: 'ALG-88' },
        { kind: 'deck', id: 'pqc' },
      ],
    },
    {
      id: 'quant-physics-math',
      title: 'Quant, Physics & Numerical Computing',
      tagline: 'Models, markets, simulation and numerical methods in Rust.',
      desc: 'Travel from option pricing, market risk and optimal execution through N-body and quantum simulation to linear algebra, number theory, geometry and numerical optimization. Algorithm primers and math/geometry deep dives support the applied projects, with a recall deck closing each module.',
      steps: [
        { kind: 'primer', id: 'primer-finance' },
        { kind: 'project', id: 'ALG-59' },
        { kind: 'project', id: 'ALG-63' },
        { kind: 'project', id: 'ALG-64' },
        { kind: 'deck', id: 'finance' },
        { kind: 'primer', id: 'primer-physics' },
        { kind: 'project', id: 'ALG-65' },
        { kind: 'project', id: 'ALG-70' },
        { kind: 'deck', id: 'physics' },
        { kind: 'primer', id: 'primer-math' },
        { kind: 'primer', id: 'primer-algorithms-math' },
        { kind: 'primer', id: 'lc-bitmask-math' },
        { kind: 'primer', id: 'lc-geometry' },
        { kind: 'project', id: 'ALG-72' },
        { kind: 'project', id: 'ALG-75' },
        { kind: 'deck', id: 'math' },
      ],
    },
    {
      id: 'bio-data-cloud',
      title: 'Bioinformatics, Data & Cloud Platform',
      tagline: 'From genomes and tables to pipelines and containers.',
      desc: 'Learn sequence formats, alignment and assembly, then master columnar analytics, lakehouse tables, streaming and query engines, and finally cloud-native architecture, SRE and observability. Practice with genome assembly, phylogenetics, MapReduce, a columnar query engine and a container runtime, with recall decks after each module.',
      steps: [
        { kind: 'primer', id: 'primer-bioinformatics' },
        { kind: 'project', id: 'ALG-93' },
        { kind: 'project', id: 'ALG-94' },
        { kind: 'deck', id: 'bioinformatics' },
        { kind: 'primer', id: 'primer-data-engineering' },
        { kind: 'project', id: 'ALG-25' },
        { kind: 'project', id: '43' },
        { kind: 'deck', id: 'data-engineering' },
        { kind: 'primer', id: 'primer-cloud' },
        { kind: 'project', id: '64' },
        { kind: 'deck', id: 'cloud-devops' },
      ],
    },
    {
      id: 'graphics-hardware',
      title: 'Graphics, Audio & Hardware Engineering',
      tagline: 'Render, synthesize, simulate and design silicon.',
      desc: 'Build rendering and audio systems with BVH ray tracing, procedural noise and DSP, then go down to the metal with digital logic, RTL verification, timing and power, RISC-V and embedded firmware. Practice with ray tracing, noise, pitch and phase-vocoder, RISC-V emulation and no_std firmware projects, and close with recall decks.',
      steps: [
        { kind: 'primer', id: 'primer-graphics-audio' },
        { kind: 'project', id: 'ALG-89' },
        { kind: 'project', id: 'ALG-90' },
        { kind: 'project', id: 'ALG-91' },
        { kind: 'deck', id: 'graphics-audio' },
        { kind: 'primer', id: 'primer-hardware-eda' },
        { kind: 'project', id: 'ALG-114' },
        { kind: 'project', id: '44' },
        { kind: 'deck', id: 'hardware-eda' },
      ],
    },
    {
      id: 'aerospace-energy-health',
      title: 'Aerospace, Energy, Health & Inclusive HCI',
      tagline: 'Safety-critical control, grids, medicine and accessible interfaces.',
      desc: 'Cover dynamics, control and state estimation with functional safety, then power grids, weather and geospatial data, clinical standards, biosignals and clinical prediction, and learning science, WCAG accessibility and inclusive interface design. Each domain pairs a primer and applied project with its recall deck, plus an embedded and robotics drill.',
      steps: [
        { kind: 'primer', id: 'primer-aerospace-control' },
        { kind: 'project', id: 'ALG-99' },
        { kind: 'project', id: 'ALG-16' },
        { kind: 'deck', id: 'aerospace-control' },
        { kind: 'deck', id: 'embedded' },
        { kind: 'primer', id: 'primer-energy-geospatial' },
        { kind: 'project', id: 'ALG-81' },
        { kind: 'deck', id: 'energy-geospatial' },
        { kind: 'primer', id: 'primer-health-informatics' },
        { kind: 'project', id: 'ALG-135' },
        { kind: 'deck', id: 'health-informatics' },
        { kind: 'primer', id: 'primer-education-hci' },
        { kind: 'project', id: '0.13' },
        { kind: 'deck', id: 'education-hci' },
      ],
    },
    {
      id: 'chemistry-economics-markets',
      title: 'Chemistry, Economics & Game Theory',
      tagline: 'Molecules, markets, incentives and strategic play.',
      desc: 'Compute molecular structure and thermodynamics, then move from microeconomics and market design to puzzles, invariants and game theory. Practice with molecular dynamics, Ising simulation, stable matching and metaheuristics, and consolidate with the chemistry and economics recall decks.',
      steps: [
        { kind: 'primer', id: 'primer-chemistry' },
        { kind: 'project', id: 'ALG-66' },
        { kind: 'project', id: 'ALG-67' },
        { kind: 'deck', id: 'chemistry' },
        { kind: 'primer', id: 'primer-economics' },
        { kind: 'primer', id: 'primer-puzzles-games' },
        { kind: 'primer', id: 'lc-backtrack-games' },
        { kind: 'project', id: 'ALG-51' },
        { kind: 'project', id: 'ALG-52' },
        { kind: 'deck', id: 'economics' },
      ],
    },
    {
      id: 'nlp-transactions',
      title: 'NLP, Knowledge Graphs & Transaction Systems',
      tagline: 'Words, triples, snapshots and serializable schedules.',
      desc: 'Build tokenizers, string and automata pipelines, BM25 retrieval and RDF-style knowledge graphs, then study transactional storage, MVCC snapshot isolation, serializability and ARIES recovery. Each half pairs readings with applied projects and a recall deck.',
      steps: [
        { kind: 'primer', id: 'primer-nlp' },
        { kind: 'primer', id: 'lc-strings' },
        { kind: 'project', id: 'ALG-77' },
        { kind: 'project', id: '31' },
        { kind: 'project', id: '58' },
        { kind: 'deck', id: 'nlp' },
        { kind: 'primer', id: 'primer-databases' },
        { kind: 'project', id: 'ALG-109' },
        { kind: 'project', id: 'ALG-108' },
        { kind: 'deck', id: 'databases' },
      ],
    },
    {
      id: 'operations-research',
      title: 'Operations Research, Supply Chain & Logistics',
      tagline: 'Optimize flow, schedules and plans under constraints.',
      desc: 'Move from graph-search and dynamic-programming foundations through LP/MIP formulations, assignment, network flow, scheduling and routing to inventory and queueing models, implementing the core algorithms in pure Rust. Finish with the operations-research recall deck.',
      steps: [
        { kind: 'primer', id: 'primer-operations-research' },
        { kind: 'primer', id: 'lc-graphs' },
        { kind: 'primer', id: 'lc-dp' },
        { kind: 'project', id: 'ALG-17' },
        { kind: 'project', id: 'ALG-36' },
        { kind: 'project', id: 'ALG-48' },
        { kind: 'project', id: 'ALG-100' },
        { kind: 'project', id: 'ALG-139' },
        { kind: 'deck', id: 'operations-research' },
      ],
    },
    {
      id: 'neuroscience-bci',
      title: 'Neuroscience, Cognition & Brain-Computer Interfaces',
      tagline: 'Signals, circuits, decoding and neuroethics.',
      desc: 'Build intuition from neurons and neural coding to EEG/ECoG/spike processing and real-time BCI decoding. Practice feature extraction with PCA, nearest-neighbor decoding, hidden-Markov sequence decoding and a real-time BCI decoder capstone, then consolidate with the neuroscience recall deck.',
      steps: [
        { kind: 'primer', id: 'primer-neuroscience-bci' },
        { kind: 'project', id: 'ALG-136' },
        { kind: 'project', id: 'ALG-126' },
        { kind: 'project', id: 'ALG-15' },
        { kind: 'project', id: '111' },
        { kind: 'deck', id: 'neuroscience' },
      ],
    },
    {
      id: 'law-ethics-privacy',
      title: 'Law, Ethics, Privacy & Technology Policy',
      tagline: 'Accountable engineering under real obligations.',
      desc: 'Pair privacy engineering and AI-governance frameworks with the cryptographic tooling that implements consent, retention, secure transport and secret sharing. Read the primer, build the KDF, secret-sharing and TLS key-schedule projects, then check your recall with the law and ethics deck.',
      steps: [
        { kind: 'primer', id: 'primer-law-ethics-privacy' },
        { kind: 'project', id: 'ALG-83' },
        { kind: 'project', id: 'ALG-125' },
        { kind: 'project', id: 'ALG-124' },
        { kind: 'deck', id: 'law-ethics' },
      ],
    },
  ];

  const state = {
    meta: null,
    projects: [],
    projectsByCode: new Map(),
    articles: [],
    articlesById: new Map(),
    articleCategories: [],
    banks: [],
    references: [],
    projectFiles: new Map(),
    runStates: new Map(),
    solved: loadStore(LS.solved, {}),
    drafts: loadStore(LS.drafts, {}),
    study: loadStore(LS.study, {}),
    read: loadStore(LS.read, {}),
    lastProject: loadStore(LS.last, null),
    prefs: loadStore(LS.prefs, { theme: 'dark', readerScale: 1 }),
    reviews: loadStore(LS.reviews, { days: {}, log: [] }),
    savedRefs: loadStore(LS.refs, {}),
    ledger: loadStore(LS.ledger, { seals: {}, sittings: [] }),
    sitting: loadStore(LS.sitting, null),
    sittingTimer: null,
    lastMintedCode: null,
    labs: null,
    manifest: null,
    offlineCopy: false,
    view: 'projects',
    mounted: null,
    selectedCode: null,
    selectedArticleId: null,
    selectedBankId: null,
    selectedLabTrack: 'all',
    selectedPathId: null,
    filters: {
      projectQuery: '',
      projectTier: 'all',
      articleQuery: '',
      articleCategory: 'all',
      refQuery: '',
      refCategory: 'all',
      refSort: 'curated',
      labQuery: '',
    },
    revealedHints: new Map(),
    currentProjectMeta: null,
    editor: null,
    studySession: null,
    studyBrowser: false,
    studyBrowserQuery: '',
    sidebarCollapsed: window.innerWidth <= 720,
    sidebarDrawerOpen: false,
    briefOpen: false,
    preserveBriefOpen: false,
    briefOpener: null,
    modalOpener: null,
    articleScrollCleanup: null,
    outputCollapsed: new Set(),
    draftSaveTimer: null,
    toastTimer: null,
    cmdkOpen: false,
    helpOpen: false,
    offlineOpen: false,
    ledgerOpen: false,
    themeMenuOpen: false,
    cmdkItems: [],
    cmdkIndex: 0,
    cmdkQuery: '',
    goPrefix: null,
    goTimer: null,
  };

  if (!state.solved || typeof state.solved !== 'object' || Array.isArray(state.solved)) state.solved = {};
  if (!state.drafts || typeof state.drafts !== 'object' || Array.isArray(state.drafts)) state.drafts = {};
  if (!state.study || typeof state.study !== 'object' || Array.isArray(state.study)) state.study = {};
  if (!state.read || typeof state.read !== 'object' || Array.isArray(state.read)) state.read = {};
  if (!state.prefs || typeof state.prefs !== 'object' || Array.isArray(state.prefs)) state.prefs = { theme: 'dark', readerScale: 1 };
  if (!['dark', 'light', 'blueprint'].includes(state.prefs.theme)) state.prefs.theme = 'dark';
  if (!SITTING_LENGTHS.includes(Number(state.prefs.sittingMinutes))) state.prefs.sittingMinutes = 40;
  const readerScale = Number(state.prefs.readerScale);
  state.prefs.readerScale = Number.isFinite(readerScale) ? Math.min(1.5, Math.max(0.8, readerScale)) : 1;
  if (!state.ledger || typeof state.ledger !== 'object' || Array.isArray(state.ledger)) state.ledger = { seals: {}, sittings: [] };
  if (!state.ledger.seals || typeof state.ledger.seals !== 'object' || Array.isArray(state.ledger.seals)) state.ledger.seals = {};
  for (const [code, seal] of Object.entries(state.ledger.seals)) {
    if (!seal || typeof seal !== 'object' || typeof seal.code !== 'string' || typeof seal.title !== 'string') {
      delete state.ledger.seals[code];
      continue;
    }
    if (typeof seal.tier !== 'string') seal.tier = 'alg';
    if (typeof seal.sealedAt !== 'string' || !Number.isFinite(Date.parse(seal.sealedAt))) seal.sealedAt = new Date().toISOString();
    seal.tests = Number.isFinite(Number(seal.tests)) ? Math.max(0, Math.floor(Number(seal.tests))) : 0;
    if (seal.elapsedMs != null && !Number.isFinite(Number(seal.elapsedMs))) seal.elapsedMs = null;
  }
  if (!Array.isArray(state.ledger.sittings)) state.ledger.sittings = [];
  state.ledger.sittings = state.ledger.sittings.filter((entry) => entry && typeof entry === 'object' && typeof entry.at === 'string' && Number.isFinite(Date.parse(entry.at))).map((entry) => ({
    at: entry.at,
    minutes: Number.isFinite(Number(entry.minutes)) ? Math.max(0, Math.min(240, Math.round(Number(entry.minutes)))) : 0,
    planned: Number.isFinite(Number(entry.planned)) ? Math.max(0, Math.min(240, Math.round(Number(entry.planned)))) : 0,
    acts: Array.isArray(entry.acts) ? entry.acts.filter((a) => typeof a === 'string' && Object.prototype.hasOwnProperty.call(ACT_LABELS, a)).slice(0, 3) : [],
    completed: !!entry.completed,
  })).slice(0, 60);
  if (state.sitting && (typeof state.sitting !== 'object' || !state.sitting.startedAt || !Number.isFinite(Date.parse(state.sitting.startedAt)) || !Number.isFinite(Number(state.sitting.minutes)) || !Array.isArray(state.sitting.acts))) state.sitting = null;
  if (state.sitting && Date.now() - Date.parse(state.sitting.startedAt) > 6 * 3600 * 1000) state.sitting = null;
  if (state.sitting) state.sitting.acts = state.sitting.acts.filter((a) => typeof a === 'string' && Object.prototype.hasOwnProperty.call(ACT_LABELS, a));
  if (!state.reviews || typeof state.reviews !== 'object' || Array.isArray(state.reviews)) state.reviews = { days: {}, log: [] };
  if (!state.reviews.days || typeof state.reviews.days !== 'object' || Array.isArray(state.reviews.days)) state.reviews.days = {};
  for (const [key, value] of Object.entries(state.reviews.days)) {
    const n = Number(value);
    if (!Number.isFinite(n) || n < 0) delete state.reviews.days[key];
    else state.reviews.days[key] = Math.floor(n);
  }
  if (!Array.isArray(state.reviews.log)) state.reviews.log = [];
  state.reviews.log = state.reviews.log.filter((entry) => entry && typeof entry === 'object' && typeof entry.bank === 'string' && typeof entry.rating === 'string').slice(-1200);
  if (!state.savedRefs || typeof state.savedRefs !== 'object' || Array.isArray(state.savedRefs)) state.savedRefs = {};
  if (!['curated', 'az'].includes(state.filters.refSort)) state.filters.refSort = 'curated';
  migrateStudyStore();
  applyPrefs();

  // ------------------------------------------------------------------ stores
  function loadStore(key, fallback) {
    try {
      const raw = localStorage.getItem(key);
      return raw == null ? fallback : JSON.parse(raw);
    } catch (_err) {
      return fallback;
    }
  }

  function saveStore(key, value) {
    try {
      localStorage.setItem(key, JSON.stringify(value));
      return true;
    } catch (_err) {
      return false;
    }
  }

  function migrateStudyStore() {
    let changed = false;
    const nowIso = new Date().toISOString();
    for (const bankId of Object.keys(state.study)) {
      const bank = state.study[bankId];
      if (!bank || typeof bank !== 'object' || Array.isArray(bank)) {
        state.study[bankId] = {};
        changed = true;
        continue;
      }
      for (const key of Object.keys(bank)) {
        const entry = bank[key];
        if (typeof entry === 'string') {
          const dueMs = entry === 'good' ? DAY_MS : entry === 'easy' ? 3 * DAY_MS : 0;
          bank[key] = {
            rating: STUDY_RATINGS.includes(entry) ? entry : 'good',
            ease: entry === 'again' ? 2.3 : 2.5,
            interval: entry === 'easy' ? 3 : entry === 'good' ? 1 : 0,
            reps: 1,
            lapses: entry === 'again' ? 1 : 0,
            due: new Date(Date.now() + dueMs).toISOString(),
            last: nowIso,
          };
          changed = true;
        } else if (entry && typeof entry === 'object' && !Array.isArray(entry)) {
          let rec = false;
          if (!STUDY_RATINGS.includes(entry.rating)) { entry.rating = 'good'; rec = true; }
          if (typeof entry.ease !== 'number' || !Number.isFinite(entry.ease)) { entry.ease = 2.5; rec = true; }
          if (typeof entry.interval !== 'number' || !Number.isFinite(entry.interval)) { entry.interval = 0; rec = true; }
          if (typeof entry.reps !== 'number') { entry.reps = 0; rec = true; }
          if (typeof entry.lapses !== 'number') { entry.lapses = 0; rec = true; }
          if (typeof entry.due !== 'string') { entry.due = nowIso; rec = true; }
          if (typeof entry.last !== 'string') { entry.last = entry.due; rec = true; }
          if (rec) changed = true;
        } else if (entry != null) {
          delete bank[key];
          changed = true;
        }
      }
    }
    if (changed) saveStore(LS.study, state.study);
  }

  function themeInfo(id) {
    return THEMES.find((t) => t.id === id) || THEMES[0];
  }

  function shortcutLabel() {
    return /Mac|iPhone|iPad/.test(navigator.platform || '') ? '⌘K' : 'Ctrl K';
  }

  function anyModalOpen() {
    return state.cmdkOpen || state.helpOpen || state.offlineOpen || state.ledgerOpen;
  }

  function captureModalOpener() {
    if (!anyModalOpen() && document.activeElement && document.activeElement !== document.body) {
      state.modalOpener = document.activeElement;
    }
  }

  function restoreFocusAfterModal() {
    if (anyModalOpen()) return;
    const opener = state.modalOpener;
    state.modalOpener = null;
    if (opener && opener.isConnected && typeof opener.focus === 'function') {
      opener.focus({ preventScroll: true });
    }
  }

  function applyPrefs() {
    const theme = themeInfo(state.prefs.theme);
    document.documentElement.dataset.theme = theme.id;
    document.documentElement.style.setProperty('--reader-scale', String(state.prefs.readerScale));
    const meta = document.querySelector('meta[name="theme-color"]');
    if (meta) meta.setAttribute('content', theme.meta);
    const btn = document.getElementById('btn-theme');
    if (btn) {
      btn.textContent = theme.icon;
      btn.title = `Atmosphere: ${theme.label} (click to change)`;
      btn.setAttribute('aria-label', `Atmosphere: ${theme.label}`);
    }
    document.querySelectorAll('[data-theme-option]').forEach((el) => {
      el.setAttribute('aria-checked', String(el.dataset.themeOption === theme.id));
    });
    const kbd = document.getElementById('cmdk-trigger-kbd');
    if (kbd) kbd.textContent = shortcutLabel();
  }

  function setTheme(themeId, opts = {}) {
    if (!THEMES.some((t) => t.id === themeId)) return;
    state.prefs.theme = themeId;
    saveStore(LS.prefs, state.prefs);
    applyPrefs();
    if (state.themeMenuOpen) closeThemeMenu(true);
    if (!opts.silent) toast(`Atmosphere · ${themeInfo(themeId).label}`, 'success');
  }

  function cycleTheme() {
    const idx = THEMES.findIndex((t) => t.id === state.prefs.theme);
    setTheme(THEMES[(idx + 1) % THEMES.length].id);
  }

  function openThemeMenu() {
    const menu = document.getElementById('theme-menu');
    const btn = document.getElementById('btn-theme');
    if (!menu) return;
    closeMoreMenu();
    menu.hidden = false;
    state.themeMenuOpen = true;
    if (btn) btn.setAttribute('aria-expanded', 'true');
    const active = menu.querySelector('.theme-option[aria-checked="true"]');
    if (active) active.focus({ preventScroll: true });
  }

  function closeThemeMenu(returnFocus) {
    const menu = document.getElementById('theme-menu');
    const btn = document.getElementById('btn-theme');
    if (!menu || menu.hidden) {
      state.themeMenuOpen = false;
      if (btn) btn.setAttribute('aria-expanded', 'false');
      return;
    }
    menu.hidden = true;
    state.themeMenuOpen = false;
    if (btn) {
      btn.setAttribute('aria-expanded', 'false');
      if (returnFocus) btn.focus();
    }
  }

  function toggleThemeMenu() {
    if (state.themeMenuOpen) closeThemeMenu(true);
    else openThemeMenu();
  }

  function setReaderScale(next, silent) {
    const clamped = Math.round(Math.min(1.5, Math.max(0.8, next)) * 20) / 20;
    if (clamped === state.prefs.readerScale) return;
    state.prefs.readerScale = clamped;
    saveStore(LS.prefs, state.prefs);
    applyPrefs();
    const label = document.getElementById('reader-scale-label');
    if (label) label.textContent = `${Math.round(clamped * 100)}%`;
    if (!silent) toast(`Article text ${Math.round(clamped * 100)}%`, '');
  }

  // ---------------------------------------------------- field ledger & seals
  function sealHash(text) {
    let h = 2166136261;
    for (let i = 0; i < text.length; i += 1) {
      h ^= text.charCodeAt(i);
      h = Math.imul(h, 16777619);
    }
    return h >>> 0;
  }

  let sealSeq = 0;
  function sealSvg(seal, size = 84) {
    const id = `sealArc${++sealSeq}`;
    const code = String(seal.code || 'RUST');
    const tier = tierInfo(seal.tier || 'alg');
    const rot = (sealHash(code) % 7) - 3;
    const compact = size < 72;
    const ticks = Array.from({ length: 36 }, (_, i) => {
      const angle = ((i * 10 - 90) * Math.PI) / 180;
      const r1 = i % 3 === 0 ? 42.5 : 44.2;
      const r2 = 46.2;
      return `<line x1="${(50 + Math.cos(angle) * r1).toFixed(2)}" y1="${(50 + Math.sin(angle) * r1).toFixed(2)}" x2="${(50 + Math.cos(angle) * r2).toFixed(2)}" y2="${(50 + Math.sin(angle) * r2).toFixed(2)}"></line>`;
    }).join('');
    const fontSize = code.length > 7 ? 12 : code.length > 5 ? 14.5 : 18;
    return `<svg class="seal-svg" width="${size}" height="${size}" viewBox="0 0 100 100" style="--seal-rot:${rot}deg" aria-hidden="true" focusable="false">
      <defs><path id="${id}" d="M 50,50 m -36.5,0 a 36.5,36.5 0 1,1 73,0 a 36.5,36.5 0 1,1 -73,0"></path></defs>
      <circle class="seal-ring-outer" cx="50" cy="50" r="47"></circle>
      <circle class="seal-ring-inner" cx="50" cy="50" r="40.5"></circle>
      <g class="seal-ticks">${ticks}</g>
      ${compact ? '' : `<text class="seal-curved"><textPath href="#${id}" startOffset="0%">RUST PRACTICE · FIELD SEAL · ${esc(code)} ·</textPath></text>`}
      <text class="seal-code" x="50" y="52" text-anchor="middle" style="font-size:${fontSize}px">${esc(code)}</text>
      <text class="seal-tier" x="50" y="64" text-anchor="middle">${esc(tier.short.toUpperCase())}</text>
    </svg>`;
  }

  function sealList() {
    const seals = state.ledger && state.ledger.seals ? Object.values(state.ledger.seals) : [];
    return seals.slice().sort((a, b) => String(b.sealedAt || '').localeCompare(String(a.sealedAt || '')));
  }

  function formatSealDate(iso) {
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return 'recently';
    return d.toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' });
  }

  function backfillSeals() {
    if (!state.ledger || !state.ledger.seals) return;
    let changed = false;
    for (const [code, when] of Object.entries(state.solved)) {
      if (state.ledger.seals[code]) continue;
      const meta = state.projectsByCode.get(code);
      state.ledger.seals[code] = {
        code,
        title: meta ? meta.title : code,
        tier: meta ? meta.tier : 'alg',
        sealedAt: typeof when === 'string' ? when : new Date().toISOString(),
        tests: meta ? meta.test_count || 0 : 0,
        elapsedMs: null,
        backfilled: true,
      };
      changed = true;
    }
    if (changed) saveStore(LS.ledger, state.ledger);
  }

  function mintSeal(code) {
    if (state.ledger.seals[code]) return { seal: state.ledger.seals[code], isNew: false };
    const meta = state.projectsByCode.get(code) || state.currentProjectMeta;
    const run = state.runStates.get(code);
    const seal = {
      code,
      title: meta ? meta.title : code,
      tier: meta ? meta.tier : 'alg',
      sealedAt: new Date().toISOString(),
      tests: (run && (run.passed || run.testCount)) || (meta ? meta.test_count : 0) || 0,
      elapsedMs: run && run.elapsedMs ? run.elapsedMs : null,
    };
    state.ledger.seals[code] = seal;
    saveStore(LS.ledger, state.ledger);
    return { seal, isNew: true };
  }

  function openLedgerModal() {
    const backdrop = document.getElementById('ledger-backdrop');
    if (!backdrop) return;
    captureModalOpener();
    closeCommandPalette();
    closeHelp();
    closeOfflineModal();
    closeSidebarDrawer();
    closeThemeMenu(false);
    state.ledgerOpen = true;
    renderLedgerModal();
    backdrop.hidden = false;
    document.body.classList.add('modal-open');
    const closeBtn = document.getElementById('btn-ledger-close');
    if (closeBtn) closeBtn.focus();
  }

  function closeLedgerModal() {
    const backdrop = document.getElementById('ledger-backdrop');
    if (!backdrop || backdrop.hidden) {
      state.ledgerOpen = false;
      return;
    }
    state.ledgerOpen = false;
    backdrop.hidden = true;
    if (!anyModalOpen()) {
      document.body.classList.remove('modal-open');
      restoreFocusAfterModal();
    }
  }

  function renderLedgerModal() {
    const body = document.getElementById('ledger-body');
    const foot = document.getElementById('ledger-foot');
    if (!body) return;
    const seals = sealList();
    const sittings = state.ledger.sittings || [];
    const totalMin = sittings.reduce((n, s) => n + (Number(s.minutes) || 0), 0);
    if (foot) {
      foot.textContent = seals.length || sittings.length
        ? `${seals.length} seal${seals.length === 1 ? '' : 's'} · ${sittings.length} sitting${sittings.length === 1 ? '' : 's'} · kept in this browser`
        : 'A local record of work done, kept in this browser.';
    }
    if (!seals.length && !sittings.length) {
      body.innerHTML = `<div class="ledger-empty">
        ${sealSvg({ code: 'RUST', tier: 'alg' }, 72)}
        <strong>No entries yet</strong>
        <span>Pass a project's hidden tests to stamp your first seal, or begin a sitting from the home page. Every seal and sitting stays in this browser.</span>
        <a class="btn btn-sm outline-accent" href="#/projects/0.01" data-ledger-go>Open project 0.01</a>
      </div>`;
      body.querySelectorAll('[data-ledger-go]').forEach((el) => el.addEventListener('click', () => closeLedgerModal()));
      return;
    }
    const sealsHtml = seals.length
      ? `<section>
          <h3 class="ledger-section-title">Seals minted</h3>
          <div class="ledger-grid">${seals.map((seal) => `<article class="ledger-entry">
            ${sealSvg(seal, 62)}
            <div class="ledger-entry-copy">
              <span class="ledger-entry-code">${esc(seal.code)} · ${esc(tierInfo(seal.tier || 'alg').short)}</span>
              <span class="ledger-entry-title">${esc(seal.title)}</span>
              <span class="ledger-entry-meta">${esc(formatSealDate(seal.sealedAt))} · ${Number(seal.tests) || 0} tests${seal.elapsedMs ? ` · ${esc(formatMs(seal.elapsedMs))}` : ''}</span>
            </div>
          </article>`).join('')}</div>
        </section>`
      : '';
    const sittingsHtml = sittings.length
      ? `<section>
          <h3 class="ledger-section-title">Sittings</h3>
          <ul class="sitting-history">${sittings.slice(0, 24).map((s) => {
            const acts = Array.isArray(s.acts) && s.acts.length
              ? s.acts.map((a) => ACT_LABELS[a] || a).join(' → ')
              : 'Quiet sitting';
            return `<li><span class="sit-when">${esc(formatSealDate(s.at))}</span><span class="sit-acts">${esc(acts)}</span><strong>${Number(s.minutes) || 0} min</strong></li>`;
          }).join('')}</ul>
        </section>`
      : '';
    body.innerHTML = `<div class="ledger-stats">
        <div class="ledger-stat"><strong>${seals.length}</strong><span>Seals minted</span></div>
        <div class="ledger-stat"><strong>${sittings.length}</strong><span>Sittings kept</span></div>
        <div class="ledger-stat"><strong>${totalMin}</strong><span>Quiet minutes</span></div>
      </div>${sealsHtml}${sittingsHtml}`;
  }

  // ---------------------------------------------------- today's sitting
  function sittingRemainingMs() {
    if (!state.sitting) return 0;
    const started = Date.parse(state.sitting.startedAt);
    const total = Math.max(1, Number(state.sitting.minutes) || 40) * 60000;
    return Math.max(0, started + total - Date.now());
  }

  function formatClock(ms) {
    const secs = Math.max(0, Math.round(ms / 1000));
    const m = Math.floor(secs / 60);
    const s = secs % 60;
    return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
  }

  function updateSittingDock() {
    const dock = document.getElementById('sitting-dock');
    if (!dock) return;
    if (!state.sitting) {
      dock.hidden = true;
      document.body.classList.remove('sitting-active');
      return;
    }
    const total = Math.max(1, Number(state.sitting.minutes) || 40) * 60000;
    const elapsed = Math.max(0, Date.now() - Date.parse(state.sitting.startedAt));
    const remaining = Math.max(0, total - elapsed);
    dock.hidden = false;
    document.body.classList.add('sitting-active');
    const label = document.getElementById('sd-label');
    if (label) label.textContent = `Quiet sitting · ${state.sitting.minutes} min`;
    const acts = Array.isArray(state.sitting.acts) ? state.sitting.acts : [];
    const meta = document.getElementById('sd-meta');
    if (meta) meta.textContent = acts.length
      ? `${acts.length}/3 acts · ${acts.map((a) => ACT_LABELS[a] || a).join(' → ')}`
      : 'Recall · Read · Build';
    const clock = document.getElementById('sd-clock');
    if (clock) clock.textContent = formatClock(remaining);
    const bar = document.getElementById('sd-progress-bar');
    if (bar) bar.style.width = `${Math.min(100, (elapsed / total) * 100)}%`;
  }

  function stopSittingTimer() {
    if (state.sittingTimer) {
      clearInterval(state.sittingTimer);
      state.sittingTimer = null;
    }
  }

  function tickSitting() {
    if (!state.sitting) {
      stopSittingTimer();
      updateSittingDock();
      return;
    }
    const total = Math.max(1, Number(state.sitting.minutes) || 40) * 60000;
    if (Date.now() - Date.parse(state.sitting.startedAt) >= total) {
      finishSitting(true);
      return;
    }
    updateSittingDock();
  }

  function startSittingTimer() {
    if (state.sittingTimer) return;
    state.sittingTimer = setInterval(tickSitting, 1000);
  }

  function syncSittingDock() {
    if (!state.sitting) {
      stopSittingTimer();
      updateSittingDock();
      return;
    }
    updateSittingDock();
    if (sittingRemainingMs() <= 0) {
      tickSitting();
      return;
    }
    startSittingTimer();
  }

  function beginSitting(minutes) {
    const m = SITTING_LENGTHS.includes(Number(minutes)) ? Number(minutes) : 40;
    state.sitting = { startedAt: new Date().toISOString(), minutes: m, acts: [] };
    saveStore(LS.sitting, state.sitting);
    syncSittingDock();
    toast(`Sitting begun · ${m} minutes`, 'success');
  }

  function noteSittingAct(act) {
    if (!state.sitting || !act) return;
    if (!state.sitting.acts.includes(act)) {
      state.sitting.acts.push(act);
      saveStore(LS.sitting, state.sitting);
    }
    const row = document.querySelector(`.plan-row[data-act="${act}"]`);
    if (row) row.classList.add('act-visited');
    updateSittingDock();
  }

  function finishSitting(completed) {
    if (!state.sitting) return;
    const s = state.sitting;
    const started = Date.parse(s.startedAt);
    const plannedMs = Math.max(1, Number(s.minutes) || 40) * 60000;
    const elapsedMs = Math.max(0, Date.now() - started);
    const minutes = completed
      ? Math.round(plannedMs / 60000)
      : Math.max(1, Math.round(Math.min(elapsedMs, plannedMs) / 60000));
    const acts = Array.from(new Set(Array.isArray(s.acts) ? s.acts : []));
    state.ledger.sittings.unshift({
      at: new Date().toISOString(),
      minutes,
      planned: Number(s.minutes) || 40,
      acts,
      completed: !!completed,
    });
    if (state.ledger.sittings.length > 60) state.ledger.sittings.length = 60;
    saveStore(LS.ledger, state.ledger);
    state.sitting = null;
    saveStore(LS.sitting, state.sitting);
    stopSittingTimer();
    updateSittingDock();
    if (document.querySelector('.welcome')) renderWelcome();
    if (state.ledgerOpen) renderLedgerModal();
    toast(completed ? `Sitting complete — ${minutes} min logged` : `Sitting closed — ${minutes} min logged`, 'success');
  }

  function dayKey(value) {
    const d = value instanceof Date ? value : new Date(value);
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, '0');
    const day = String(d.getDate()).padStart(2, '0');
    return `${y}-${m}-${day}`;
  }

  function startOfDay(value) {
    const d = value instanceof Date ? new Date(value.getTime()) : new Date(value);
    d.setHours(0, 0, 0, 0);
    return d;
  }

  function formatDueShort(dueIso) {
    const due = new Date(dueIso);
    const now = new Date();
    const diffDays = Math.floor((startOfDay(due) - startOfDay(now)) / DAY_MS);
    if (diffDays < 0) return 'due';
    if (diffDays === 0) return due.getTime() <= now.getTime() ? 'due' : 'today';
    if (diffDays === 1) return 'tomorrow';
    if (diffDays < 30) return `in ${diffDays}d`;
    return `in ${Math.round(diffDays / 30)}mo`;
  }

  function flushDrafts() {
    if (state.draftSaveTimer) {
      clearTimeout(state.draftSaveTimer);
      state.draftSaveTimer = null;
    }
    saveStore(LS.drafts, state.drafts);
  }

  // ----------------------------------------------------------------- helpers
  function esc(value) {
    return String(value == null ? '' : value).replace(/[&<>"']/g, (ch) => ({
      '&': '&amp;',
      '<': '&lt;',
      '>': '&gt;',
      '"': '&quot;',
      "'": '&#39;',
    }[ch]));
  }

  function formatMs(ms) {
    const n = Number(ms) || 0;
    return n >= 1000 ? `${(n / 1000).toFixed(n % 1000 === 0 ? 0 : 1)}s` : `${n} ms`;
  }

  function mdInline(text) {
    try {
      return DOMPurify.sanitize(marked.parseInline(String(text == null ? '' : text), { async: false }));
    } catch (_err) {
      return esc(text);
    }
  }

  function mdBlock(text) {
    try {
      return DOMPurify.sanitize(marked.parse(String(text == null ? '' : text), { async: false }));
    } catch (_err) {
      return `<pre>${esc(text)}</pre>`;
    }
  }

  function enhanceMarkdown(root) {
    if (!root) return;
    root.querySelectorAll('pre code').forEach((block) => {
      try {
        if (window.hljs) window.hljs.highlightElement(block);
      } catch (_err) {
        /* highlighting is best-effort */
      }
    });
    root.querySelectorAll('pre').forEach((pre) => {
      if (pre.parentElement && pre.parentElement.classList.contains('code-block')) return;
      const wrap = document.createElement('div');
      wrap.className = 'code-block';
      pre.parentNode.insertBefore(wrap, pre);
      wrap.appendChild(pre);
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'copy-code';
      btn.textContent = 'Copy';
      btn.title = 'Copy code';
      btn.setAttribute('aria-label', 'Copy code');
      btn.addEventListener('click', () => {
        const text = pre.textContent || '';
        if (navigator.clipboard && navigator.clipboard.writeText) {
          navigator.clipboard.writeText(text).then(() => {
            btn.textContent = 'Copied';
            setTimeout(() => { if (btn.isConnected) btn.textContent = 'Copy'; }, 1400);
          }).catch(() => toast('Could not copy code', 'error'));
        } else {
          toast('Clipboard is unavailable in this browser', 'error');
        }
      });
      wrap.appendChild(btn);
    });
    root.querySelectorAll('a').forEach((a) => {
      const href = a.getAttribute('href') || '';
      if (/^https?:\/\//i.test(href)) {
        a.target = '_blank';
        a.rel = 'noopener noreferrer';
      }
    });
  }

  function linkifyRef(text) {
    const escaped = esc(text);
    return escaped.replace(/(https?:\/\/[^\s<]+)/g, (url) =>
      `<a href="${url}" target="_blank" rel="noopener noreferrer">${url}</a>`);
  }

  function resolveRefUrl(url) {
    if (/^(https?:|mailto:|#)/i.test(url)) return url;
    return REPO_BLOB_BASE + String(url).replace(/^\.\//, '').replace(/^\/+/, '');
  }

  function tierInfo(id) {
    return TIERS.find((t) => t.id === id) || { id, short: id, full: id };
  }

  function toast(message, kind) {
    const root = document.getElementById('toast-root');
    if (!root) return;
    const duplicate = Array.from(root.children).find((child) => child.textContent === message);
    if (duplicate) duplicate.remove();
    while (root.children.length >= 3) root.firstElementChild.remove();
    const el = document.createElement('div');
    el.className = `toast ${kind || ''}`.trim();
    el.textContent = message;
    root.appendChild(el);
    setTimeout(() => {
      el.style.transition = 'opacity .2s, transform .2s';
      el.style.opacity = '0';
      el.style.transform = 'translateY(4px)';
      setTimeout(() => el.remove(), 220);
    }, 2600);
  }

  function copyText(text, okMessage) {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text)
        .then(() => { if (okMessage) toast(okMessage, 'success'); })
        .catch(() => toast('Could not copy to clipboard', 'error'));
    } else {
      toast('Clipboard is unavailable in this browser', 'error');
    }
  }

  // ------------------------------------------------------------ WASM bridge
  let wasm = null;

  async function initWasm() {
    const url = 'rust_practice_web.wasm?v=849462e17b19';
    const response = await fetch(url);
    if (!response.ok) throw new Error(`failed to fetch ${url}: HTTP ${response.status}`);
    let instance;
    try {
      instance = (await WebAssembly.instantiateStreaming(response.clone(), {})).instance;
    } catch (_streamErr) {
      const bytes = await response.arrayBuffer();
      instance = (await WebAssembly.instantiate(bytes, {})).instance;
    }
    wasm = instance.exports;
    if (!wasm || typeof wasm.api_call !== 'function') {
      throw new Error('WASM module is missing the api_call export');
    }
  }

  function wasmCall(request) {
    const encoder = new TextEncoder();
    const decoder = new TextDecoder();
    const input = encoder.encode(JSON.stringify(request));
    const inPtr = wasm.wasm_alloc(input.length);
    new Uint8Array(wasm.memory.buffer, inPtr, input.length).set(input);
    const outPtr = wasm.api_call(inPtr, input.length);
    const outLen = wasm.api_result_len();
    const output = new Uint8Array(wasm.memory.buffer, outPtr, outLen).slice();
    wasm.wasm_dealloc(inPtr, input.length);
    const parsed = JSON.parse(decoder.decode(output));
    if (parsed && parsed.error) throw new Error(parsed.error);
    return parsed;
  }

  function updateTopProgress() {
    const el = document.getElementById('solved-count');
    if (el) el.textContent = String(Object.keys(state.solved).length);
  }

  function randomProjectPick() {
    const unsolved = state.projects.filter((p) => !state.solved[p.code]);
    const starter = unsolved.filter((p) => p.tier === 'tier0' || p.tier === 'tier1');
    const pool = starter.length ? starter : (unsolved.length ? unsolved : state.projects);
    return pool.length ? pool[Math.floor(Math.random() * pool.length)] : null;
  }

  function updateCounts() {
    const np = document.getElementById('nav-projects-count');
    const na = document.getElementById('nav-primers-count');
    const nl = document.getElementById('nav-labs-count');
    if (np) np.textContent = String(state.projects.length);
    if (na) na.textContent = String(state.articles.length);
    if (nl) {
      const count = state.labs && Array.isArray(state.labs.labs) ? state.labs.labs.length : (state.meta && state.meta.lab_count) || 0;
      nl.textContent = String(count);
    }
    updateTopProgress();
  }

  // ----------------------------------------------------------------- router
  function parseRoute() {
    const raw = (location.hash || '').replace(/^#\/?/, '');
    return raw.split('/').filter(Boolean).map((part) => {
      try {
        return decodeURIComponent(part);
      } catch (_err) {
        return part;
      }
    });
  }

  function setActiveNav(view) {
    document.querySelectorAll('.mainnav a[data-nav]').forEach((a) => {
      const active = a.dataset.nav === view;
      a.classList.toggle('active', active);
      if (active) a.setAttribute('aria-current', 'page');
      else a.removeAttribute('aria-current');
    });
  }

  function handleRoute() {
    flushDrafts();
    const wasProjectBriefOpen = state.briefOpen && state.view === 'projects' && !!state.selectedCode;
    state.briefOpen = false;
    state.preserveBriefOpen = wasProjectBriefOpen;
    closeCommandPalette();
    closeHelp();
    closeOfflineModal();
    closeLedgerModal();
    closeSidebarDrawer();
    closeThemeMenu(false);
    if (state.articleScrollCleanup) {
      state.articleScrollCleanup();
      state.articleScrollCleanup = null;
    }
    closeMoreMenu();
    const parts = parseRoute();
    let view = parts[0] || 'projects';
    if (!['projects', 'primers', 'study', 'labs', 'paths', 'references'].includes(view)) view = 'projects';
    state.view = view;
    state.selectedCode = view === 'projects' ? (parts[1] || null) : null;
    state.selectedArticleId = view === 'primers' ? (parts[1] || null) : null;
    state.selectedBankId = view === 'study' ? (parts[1] || null) : null;
    state.selectedLabTrack = view === 'labs' ? (parts[1] || 'all') : 'all';
    state.selectedPathId = view === 'paths' ? (parts[1] || null) : null;
    state.studyBrowser = false;
    state.studyBrowserQuery = '';
    if (!(state.preserveBriefOpen && view === 'projects' && parts[1])) state.preserveBriefOpen = false;
    setActiveNav(view);
    if (view === 'projects') showProjects();
    else if (view === 'primers') showPrimers();
    else if (view === 'study') showStudy();
    else if (view === 'labs') showLabs();
    else if (view === 'paths') showPaths();
    else showReferences();
    const announcer = document.getElementById('route-announcer');
    if (announcer) {
      const labels = { projects: 'Projects', primers: 'Primers', study: 'Study', labs: 'Labs', paths: 'Learning paths', references: 'References' };
      announcer.textContent = `${labels[view] || 'View'} loaded`;
    }
  }

  // --------------------------------------------------------------- projects
  function buildProjectsShell() {
    document.getElementById('view-root').innerHTML = `
      <div class="projects-layout">
        <aside class="sidebar" aria-label="Projects filters">
          <div class="sidebar-head">
            <div class="sidebar-title-row">
              <span class="sidebar-title">Projects</span>
              <span class="sidebar-sub" id="project-count-label">300</span>
            </div>
            <div class="search-wrap">
              <input id="project-search" class="input" type="search" placeholder="Search code, title, concepts…" aria-label="Search projects" autocomplete="off" spellcheck="false">
              <button class="search-clear" id="project-search-clear" type="button" title="Clear search" aria-label="Clear project search" hidden>×</button>
            </div>
            <select id="tier-select" class="select" aria-label="Filter by tier"></select>
          </div>
          <div class="sidebar-list" id="project-list"></div>
        </aside>
        <section class="workspace" id="workspace"></section>
      </div>`;
    state.mounted = 'projects';

    const input = document.getElementById('project-search');
    const clear = document.getElementById('project-search-clear');
    input.value = state.filters.projectQuery;
    syncClearButton(input, clear);

    input.addEventListener('input', () => {
      state.filters.projectQuery = input.value;
      syncClearButton(input, clear);
      renderProjectList();
    });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') {
        input.value = '';
        state.filters.projectQuery = '';
        syncClearButton(input, clear);
        renderProjectList();
      }
    });
    clear.addEventListener('click', () => {
      input.value = '';
      state.filters.projectQuery = '';
      syncClearButton(input, clear);
      input.focus();
      renderProjectList();
    });

    const tierSelect = document.getElementById('tier-select');
    tierSelect.addEventListener('change', () => {
      state.filters.projectTier = tierSelect.value;
      renderProjectList();
    });

    document.getElementById('project-list').addEventListener('click', (e) => {
      const btn = e.target.closest('.project-item');
      if (!btn) return;
      location.hash = `#/projects/${encodeURIComponent(btn.dataset.code)}`;
    });
    applySidebarState();
  }

  function syncClearButton(input, clear) {
    if (clear) clear.hidden = !input.value;
  }

  function tierCount(tierId) {
    if (tierId === 'all') return state.projects.length;
    return state.projects.filter((p) => p.tier === tierId).length;
  }

  function renderTierPills() {
    const el = document.getElementById('tier-select');
    if (!el) return;
    el.innerHTML = TIERS.map((t) =>
      `<option value="${esc(t.id)}">${esc(t.full)} · ${tierCount(t.id)}</option>`).join('');
    el.value = state.filters.projectTier;
  }

  function applySidebarState() {
    const layout = document.querySelector('.projects-layout');
    if (layout) layout.classList.toggle('sidebar-hidden', !!state.sidebarCollapsed);
    const btn = document.getElementById('btn-sidebar-toggle');
    if (btn) {
      btn.classList.toggle('active', state.sidebarCollapsed);
      btn.title = state.sidebarCollapsed ? 'Show project list' : 'Hide project list';
    }
  }

  function updateMobileTopbarHeight() {
    const bar = document.querySelector('.topbar');
    if (!bar) return;
    const h = Math.round(bar.getBoundingClientRect().height);
    if (h > 0) document.documentElement.style.setProperty('--mobile-topbar-h', `${h}px`);
  }

  function setSidebarDrawer(open) {
    const want = !!open && window.innerWidth <= 720;
    state.sidebarDrawerOpen = want;
    document.body.classList.toggle('sidebar-open', want);
    const scrim = document.getElementById('sidebar-scrim');
    if (scrim) scrim.hidden = !want;
    const btn = document.getElementById('btn-menu');
    if (btn) {
      btn.setAttribute('aria-expanded', String(want));
      btn.setAttribute('aria-label', want ? 'Close library sidebar' : 'Browse library sidebar');
      btn.title = want ? 'Close library' : 'Browse library';
    }
    if (want) updateMobileTopbarHeight();
  }

  function closeSidebarDrawer() {
    if (state.sidebarDrawerOpen) setSidebarDrawer(false);
  }

  function refreshEditor() {
    requestAnimationFrame(() => {
      if (state.editor) {
        try { state.editor.refresh(); } catch (_err) { /* noop */ }
      }
    });
  }

  function filteredProjects() {
    const q = state.filters.projectQuery.trim().toLowerCase();
    const tier = state.filters.projectTier;
    return state.projects.filter((p) => {
      if (tier !== 'all' && p.tier !== tier) return false;
      if (!q) return true;
      return [p.code, p.id, p.title, p.summary, p.concepts, p.stack, p.sub_tier || '']
        .some((field) => String(field).toLowerCase().includes(q));
    });
  }

  function projectItemHtml(p) {
    const solved = !!state.solved[p.code];
    const active = state.selectedCode === p.code;
    return `<button type="button" class="project-item ${active ? 'active' : ''} ${solved ? 'solved' : ''}" data-code="${esc(p.code)}">
      <span class="tier-dot t-${esc(p.tier)}"></span>
      <span class="item-code">${esc(p.code)}</span>
      <span class="item-title">${esc(p.title)}</span>
      <span class="item-check">${solved ? '✓' : ''}</span>
    </button>`;
  }

  function renderProjectList() {
    const listEl = document.getElementById('project-list');
    if (!listEl) return;
    const q = state.filters.projectQuery.trim();
    const tier = state.filters.projectTier;
    const matches = filteredProjects();
    const label = document.getElementById('project-count-label');
    if (label) {
      label.textContent = (q || tier !== 'all') ? `${matches.length} / ${state.projects.length}` : String(state.projects.length);
    }
    if (!matches.length) {
      listEl.innerHTML = `<div class="empty-state"><strong>No projects found</strong><span>Try a different search or tier.</span></div>`;
      return;
    }
    if (tier === 'all') {
      let html = '';
      for (const t of TIERS.slice(1)) {
        const group = matches.filter((p) => p.tier === t.id);
        if (!group.length) continue;
        html += `<div class="tier-group-head"><span class="tier-dot t-${esc(t.id)}"></span>${esc(t.short)}<span class="line"></span><span>${group.length}</span></div>`;
        html += group.map(projectItemHtml).join('');
      }
      listEl.innerHTML = html;
    } else {
      listEl.innerHTML = `<div class="list-meta">${matches.length} project${matches.length === 1 ? '' : 's'} · ${esc(tierInfo(tier).full)}</div>` + matches.map(projectItemHtml).join('');
    }
  }

  function updateActiveProjectItem() {
    document.querySelectorAll('.project-item').forEach((el) => {
      const active = el.dataset.code === state.selectedCode;
      el.classList.toggle('active', active);
      if (active && el.scrollIntoView) el.scrollIntoView({ block: 'nearest' });
    });
  }

  function showProjects() {
    if (state.mounted !== 'projects') buildProjectsShell();
    renderTierPills();
    renderProjectList();
    if (state.selectedCode) openProject(state.selectedCode);
    else renderWelcome();
  }

  function openProject(code) {
    const ws = document.getElementById('workspace');
    if (!ws) return;
    const meta = state.projects.find((p) => p.code === code)
      || state.projects.find((p) => p.code.toLowerCase() === String(code).toLowerCase())
      || state.projects.find((p) => p.id.toLowerCase() === String(code).toLowerCase());
    if (!meta) {
      state.currentProjectMeta = null;
      state.selectedCode = null;
      ws.innerHTML = `<div class="empty-state"><strong>Project not found</strong><span>Unknown project “${esc(code)}”.</span><div style="margin-top:14px"><a class="btn" href="#/projects">Back to the catalogue</a></div></div>`;
      return;
    }
    state.selectedCode = meta.code;
    state.lastProject = meta.code;
    saveStore(LS.last, state.lastProject);
    let files = state.projectFiles.get(meta.code);
    if (!files) {
      try {
        const res = wasmCall({ action: 'project', code: meta.code });
        files = res.project;
      } catch (err) {
        files = { error: err.message };
      }
      state.projectFiles.set(meta.code, files);
    }
    if (files.error) {
      state.currentProjectMeta = null;
      ws.innerHTML = `<div class="empty-state"><strong>Could not load project files</strong><span>${esc(files.error)}</span><div style="margin-top:14px"><a class="btn" href="#/projects">Back to the catalogue</a></div></div>`;
      return;
    }
    noteSittingAct('build');
    updateActiveProjectItem();
    renderProjectWorkspace(meta, files);
  }

  function renderWelcome() {
    state.currentProjectMeta = null;
    const ws = document.getElementById('workspace');
    if (!ws) return;
    const total = state.projects.length;
    const last = state.lastProject ? state.projectsByCode.get(state.lastProject) : null;
    const studyStats = globalStudyStats();
    const readCount = Object.keys(state.read).length;
    const solvedCount = Object.keys(state.solved).length;
    const labCount = state.labs && Array.isArray(state.labs.labs) ? state.labs.labs.length : (state.meta && state.meta.lab_count) || 0;
    const refTotal = state.references.reduce((n, c) => n + c.entries.length, 0);
    const dueNow = studyStats.dueNow;
    const todayReviews = studyStats.todayReviews;
    const goal = DAILY_REVIEW_GOAL;
    const goalPct = Math.min(100, Math.round((todayReviews / goal) * 100));
    const ringR = 32;
    const ringC = 2 * Math.PI * ringR;
    const ringOffset = ringC * (1 - goalPct / 100);
    const projectPct = total ? Math.round((solvedCount / total) * 100) : 0;
    const primerPct = state.articles.length ? Math.round((readCount / state.articles.length) * 100) : 0;
    const cardsPct = studyStats.totalCards ? Math.round((studyStats.known / studyStats.totalCards) * 100) : 0;

    const nextUnread = state.articles.find((a) => !state.read[a.id]) || null;
    const nextUnsolved = state.projects.find((p) => !state.solved[p.code]) || null;
    const dueDecks = state.banks
      .map((bank) => ({ bank, stats: studyStats.perBank.get(bank.id) || { dueNow: 0, seen: 0, total: bank.cards.length } }))
      .filter((item) => item.stats.dueNow > 0)
      .sort((a, b) => b.stats.dueNow - a.stats.dueNow);
    const firstDue = dueDecks[0] || null;
    const reviewHref = firstDue ? `#/study/${encodeURIComponent(firstDue.bank.id)}` : '#/study';
    const reviewDone = dueNow === 0 || todayReviews >= goal;

    const weekDots = [];
    const todayStart = startOfDay(new Date());
    for (let i = 6; i >= 0; i -= 1) {
      const d = new Date(todayStart.getTime() - i * DAY_MS);
      const key = dayKey(d);
      const count = state.reviews.days[key] || 0;
      const level = count >= goal ? 'hit' : count > 0 ? 'warm' : '';
      weekDots.push(`<span class="week-dot ${level}" title="${key}: ${count} review${count === 1 ? '' : 's'}"></span>`);
    }

    const planItems = [
      {
        act: 'review',
        step: PLAN_STEPS.review,
        done: reviewDone,
        title: 'Review due cards',
        sub: dueNow
          ? `${dueNow} cards waiting · ${todayReviews}/${goal} reviews done today`
          : `All caught up — ${todayReviews} reviews today`,
        cta: todayReviews >= goal ? 'Review again' : 'Start review',
        href: reviewHref,
      },
      {
        act: 'read',
        step: PLAN_STEPS.read,
        done: !nextUnread,
        title: nextUnread ? `Read “${nextUnread.title}”` : 'All primers read',
        sub: nextUnread
          ? `${ARTICLE_CATS[nextUnread.category] || nextUnread.category} · ${nextUnread.est_minutes} min · ${readCount}/${state.articles.length} read`
          : `${state.articles.length} primers read — revisit any deep dive`,
        cta: nextUnread ? 'Read primer' : 'Browse primers',
        href: nextUnread ? `#/primers/${encodeURIComponent(nextUnread.id)}` : '#/primers',
      },
      {
        act: 'build',
        step: PLAN_STEPS.build,
        done: !nextUnsolved,
        title: nextUnsolved ? `Build ${nextUnsolved.code} · ${nextUnsolved.title}` : `All ${total} projects solved`,
        sub: nextUnsolved
          ? `${tierInfo(nextUnsolved.tier).short} · ${nextUnsolved.stack || 'Rust'} · ${solvedCount}/${total} solved`
          : `${solvedCount}/${total} solved — pick a stretch challenge`,
        cta: nextUnsolved ? 'Open project' : 'Browse projects',
        href: nextUnsolved ? `#/projects/${encodeURIComponent(nextUnsolved.code)}` : '#/projects',
      },
    ];

    const sittingActs = state.sitting && Array.isArray(state.sitting.acts) ? state.sitting.acts : [];
    const planHtml = planItems.map((item) => `
      <a class="plan-row ${item.done ? 'done' : ''} ${sittingActs.includes(item.act) ? 'act-visited' : ''}" ${state.sitting ? `data-act="${item.act}"` : ''} href="${item.href}">
        <span class="plan-num" aria-hidden="true">${item.step}</span>
        <span class="plan-check" aria-hidden="true">${item.done ? '✓' : ''}</span>
        <span class="plan-copy">
          <span class="plan-title">${esc(item.title)}</span>
          <span class="plan-sub">${esc(item.sub)}</span>
        </span>
        <span class="plan-cta">${esc(item.cta)} →</span>
      </a>`).join('');

    const sittingPref = SITTING_LENGTHS.includes(Number(state.prefs.sittingMinutes)) ? Number(state.prefs.sittingMinutes) : 40;
    const sittingActive = !!state.sitting;
    const sittingLeft = sittingActive ? sittingRemainingMs() : 0;
    const nextAct = planItems.find((item) => !item.done) || planItems[0];
    const nextActVerb = nextAct.act === 'review' ? 'recall' : nextAct.act === 'read' ? 'reading' : 'building';
    const sittingControls = sittingActive
      ? `<span class="sitting-active-chip">In progress · ${formatClock(sittingLeft)}</span>
         <a class="btn btn-sm btn-primary" href="${nextAct.href}">Resume ${nextActVerb}</a>
         <button type="button" class="btn btn-sm btn-quiet" id="btn-end-sitting">End sitting</button>`
      : `<div class="sitting-length" role="group" aria-label="Sitting length">${SITTING_LENGTHS.map((m) => `<button type="button" class="sitting-pill ${m === sittingPref ? 'active' : ''}" data-sitting-min="${m}" aria-pressed="${m === sittingPref}">${m}m</button>`).join('')}</div>
         <button type="button" class="btn btn-sm btn-primary" id="btn-begin-sitting">Begin sitting · ${sittingPref}m</button>`;

    const seals = sealList();
    const recentSeals = seals.slice(0, 3);
    const sittingLog = state.ledger.sittings || [];
    const quietMinutes = sittingLog.reduce((n, entry) => n + (Number(entry.minutes) || 0), 0);
    const ledgerBand = `
      <section class="welcome-ledger" aria-labelledby="ledger-home-title">
        <div class="wt-head">
          <h2 id="ledger-home-title">Field ledger</h2>
          <button type="button" class="wt-link wt-link-btn" id="btn-open-ledger">Open ledger →</button>
        </div>
        <div class="ledger-band">
          <div class="ledger-band-main">
            <div class="ledger-band-copy">
              <div class="ledger-band-kicker">A record of work done</div>
              <div class="ledger-band-title">${seals.length ? `${seals.length} seal${seals.length === 1 ? '' : 's'} in your ledger` : 'No seals yet'}</div>
              <div class="ledger-band-stats"><span>${seals.length} seal${seals.length === 1 ? '' : 's'}</span><span>${sittingLog.length} sitting${sittingLog.length === 1 ? '' : 's'}</span><span>${quietMinutes} quiet min</span></div>
            </div>
            ${recentSeals.length
              ? `<div class="ledger-seals-mini">${recentSeals.map((seal) => `<button type="button" class="ledger-mini" data-ledger-open title="${esc(seal.title)}">${sealSvg(seal, 29)}<span>${esc(seal.code)}</span></button>`).join('')}</div>`
              : `<div class="ledger-empty-line">Pass a project's hidden tests to stamp your first seal — it stays in this browser.</div>`}
          </div>
          <div class="ledger-band-action"><button type="button" class="btn btn-sm btn-quiet" id="btn-open-ledger-2">View ledger</button></div>
        </div>
      </section>`;

    const pathCards = LEARNING_PATHS.slice(0, 4).map((path) => {
      const prog = pathProgress(path);
      return `<a class="path-card" href="#/paths/${encodeURIComponent(path.id)}">
        <span class="path-card-kicker">Learning path</span>
        <span class="path-card-title">${esc(path.title)}</span>
        <span class="path-card-desc">${esc(path.tagline)}</span>
        <span class="path-card-progress"><i style="width:${prog.percent}%"></i></span>
        <span class="path-card-meta">${prog.doneSteps}/${prog.total} steps · ${prog.percent}%</span>
      </a>`;
    }).join('');

    const tierButtons = TIERS.slice(1).map((t) =>
      `<button type="button" class="tier-card-btn" data-welcome-tier="${esc(t.id)}" title="${esc(t.full)}">
        <span class="tier-dot t-${esc(t.id)}"></span>
        <span class="tier-name">${esc(t.full)}</span>
        <span class="tier-n">${tierCount(t.id)}</span>
      </button>`).join('');
    const featured = [
      { href: '#/primers/rust-low-level-systems', kicker: 'Systems track', title: 'Memory, atomics, layout & profiling', desc: 'Allocators, lock-free structures, memory ordering, SIMD and perf.' },
      { href: '#/primers/gpu-kernel-programming', kicker: 'GPU track', title: 'CUDA/WGSL to FlashAttention', desc: 'Execution model, tiling, bank conflicts, wgpu compute and Triton.' },
      { href: '#/primers/llm-ai-crash-course', kicker: 'AI & LLM crash course', title: 'From perceptron to tiny GPT', desc: 'Search, backprop, attention, LoRA, alignment and scaling laws.' },
      { href: '#/primers/deepseek-innovations', kicker: 'DeepSeek', title: 'MLA, DeepSeekMoE, MTP, GRPO', desc: 'The V2/V3/R1 architecture and reasoning recipe, with Rust labs.' },
      { href: '#/primers/networking-crash-course', kicker: 'Networking crash course', title: 'Packets, TCP/IP, QUIC & BBR', desc: 'Wire formats, checksums, routing, congestion control, DNS and HTTP/2.' },
      { href: '#/labs', kicker: 'Rust Labs', title: `${labCount} hands-on labs`, desc: 'ML/LLM, DeepSeek, AI & networking crash courses, GPU kernels, Candle and Burn.' },
    ].map((f) => `
      <a class="welcome-feature-card" href="${f.href}">
        <span class="wfc-kicker">${esc(f.kicker)}</span>
        <span class="wfc-title">${esc(f.title)}</span>
        <span class="wfc-desc">${esc(f.desc)}</span>
      </a>`).join('');

    ws.innerHTML = `
      <div class="welcome">
        <div class="welcome-inner">
          <h1>A quiet place<br>to <em>practice Rust.</em></h1>
          <p class="hero-sub">The <strong>rust_practice</strong> study room — primers that teach Rust from first principles, 300 projects from first steps to grandmaster, new deep dives into compilers, operating systems, distributed systems, databases, security and testing, and spaced-repetition decks for everything. Drafts and progress stay in this browser, no account needed.</p>
          <div class="hero-actions">
            ${last
              ? `<button type="button" class="btn btn-primary" id="btn-resume" title="${esc(last.title)}">Continue ${esc(last.code)}</button>`
              : `<button type="button" class="btn btn-primary" id="btn-start">Start with project 0.01</button>`}
            <button type="button" class="btn btn-quiet" id="btn-browse-projects">Browse all projects</button>
            <button type="button" class="btn btn-quiet" id="btn-random">Pick one for me</button>
            <button type="button" class="btn btn-quiet" id="btn-open-cmdk">Search anything <kbd>${esc(shortcutLabel())}</kbd></button>
          </div>
          <a class="welcome-path" href="#/primers/rust-self-study-path">New to Rust? Read the self-study path →</a>

          <section class="library-strip" aria-label="Library at a glance">
            <a href="#/projects"><strong>${total}</strong><span>projects</span></a>
            <a href="#/primers"><strong>${state.articles.length}</strong><span>primers</span></a>
            <a href="#/study"><strong>${state.banks.length}</strong><span>decks</span></a>
            <a href="#/study"><strong>${studyStats.totalCards}</strong><span>cards</span></a>
            <a href="#/labs"><strong>${labCount}</strong><span>labs</span></a>
            <a href="#/references"><strong>${refTotal}</strong><span>references</span></a>
          </section>

          <div class="offline-banner" role="region" aria-label="Offline copy">
            <span class="ob-icon" aria-hidden="true">${state.offlineCopy ? '✓' : '↓'}</span>
            <span class="ob-copy">
              ${state.offlineCopy
                ? '<strong>You are running the offline copy</strong><span>Everything here lives on this machine — progress is stored in this browser.</span>'
                : '<strong>Take the studio with you</strong><span>One static zip with every primer, deck, lab and reference — host it locally or share it.</span>'}
            </span>
            ${state.offlineCopy
              ? '<span class="badge green">Offline copy</span>'
              : '<button type="button" class="btn btn-sm outline-accent" id="btn-open-offline">Download offline copy</button>'}
          </div>

          <section class="welcome-dash" aria-label="Your progress">
            <a class="wd-stat" href="#/projects">
              <span class="wd-value">${solvedCount}<small>/${total}</small></span>
              <span class="wd-label">Projects solved</span>
              <span class="wd-bar"><i style="width:${projectPct}%"></i></span>
            </a>
            <a class="wd-stat" href="#/primers">
              <span class="wd-value">${readCount}<small>/${state.articles.length}</small></span>
              <span class="wd-label">Primers read</span>
              <span class="wd-bar"><i style="width:${primerPct}%"></i></span>
            </a>
            <a class="wd-stat" href="#/study">
              <span class="wd-value">${studyStats.known}<small>/${studyStats.totalCards}</small></span>
              <span class="wd-label">Cards known</span>
              <span class="wd-bar"><i style="width:${cardsPct}%"></i></span>
            </a>
            <a class="wd-stat ${dueNow ? 'accent' : ''}" href="${reviewHref}">
              <span class="wd-value">${dueNow}</span>
              <span class="wd-label">Cards due</span>
              <span class="wd-bar accent"><i style="width:${goalPct}%"></i></span>
              <span class="wd-note">${todayReviews}/${goal} reviewed today</span>
            </a>
          </section>

          <div class="home-grid">
            <section class="today-plan sitting-card" aria-labelledby="today-title">
              <div class="sitting-head">
                <div>
                  <div class="sitting-kicker">Today's sitting</div>
                  <h2 id="today-title">Three quiet acts</h2>
                  <p class="sitting-intro">${sittingActive ? `In progress · ${formatClock(sittingLeft)} remaining` : 'Recall, read, then build — one deliberate pass, at your own pace.'}</p>
                </div>
                <div class="sitting-controls">${sittingControls}</div>
              </div>
              <div class="plan-list">${planHtml}</div>
            </section>

            <section class="goal-card" aria-labelledby="goal-title">
              <div class="goal-card-head">
                <div>
                  <div class="goal-kicker">Daily goal</div>
                  <h3 id="goal-title">${goal} reviews a day</h3>
                </div>
                <span class="streak-pill">${studyStats.streak}-day streak</span>
              </div>
              <div class="goal-body">
                <div class="goal-ring" role="img" aria-label="${todayReviews} of ${goal} reviews completed today">
                  <svg viewBox="0 0 80 80" aria-hidden="true">
                    <circle class="goal-ring-bg" cx="40" cy="40" r="${ringR}"></circle>
                    <circle class="goal-ring-fg" cx="40" cy="40" r="${ringR}" stroke-dasharray="${ringC.toFixed(1)}" stroke-dashoffset="${ringOffset.toFixed(1)}"></circle>
                  </svg>
                  <div class="goal-ring-center"><strong>${todayReviews}</strong><span>/${goal}</span></div>
                </div>
                <div class="goal-info">
                  <div class="goal-line"><strong>${goalPct}%</strong> of today's goal</div>
                  <div class="week-dots" title="Reviews over the last 7 days">${weekDots.join('')}</div>
                  <div class="goal-note">${goalPct >= 100 ? 'Goal met — nice work.' : `${Math.max(0, goal - todayReviews)} reviews to go today.`}</div>
                </div>
              </div>
              <a class="btn btn-sm btn-quiet goal-action" href="${reviewHref}">${reviewDone ? 'Keep reviewing' : 'Start review session'} →</a>
            </section>
          </div>

          ${ledgerBand}

          <section class="welcome-paths" aria-labelledby="paths-title">
            <div class="wt-head">
              <h2 id="paths-title">Learning paths</h2>
              <a class="wt-link" href="#/paths">All ${LEARNING_PATHS.length} paths →</a>
            </div>
            <div class="path-teaser-grid">${pathCards}</div>
          </section>

          <section class="welcome-features" aria-labelledby="featured-title">
            <div class="wt-head">
              <h2 id="featured-title">Featured tracks &amp; labs</h2>
              <span>Systems · GPU · AI · DeepSeek · Networking</span>
            </div>
            <div class="welcome-feature-grid">${featured}</div>
          </section>

          <section class="welcome-tiers" aria-labelledby="tiers-title">
            <div class="wt-head">
              <h2 id="tiers-title">Browse by tier</h2>
              <span>${total} projects · start at Tier 0</span>
            </div>
            <div class="tier-grid">${tierButtons}</div>
          </section>

          <p class="welcome-foot">
            <a href="${REPO_URL}" target="_blank" rel="noopener noreferrer">Source on GitHub ↗</a>
            <span class="dot-sep">·</span>
            <span>Tests run on <a href="https://play.rust-lang.org" target="_blank" rel="noopener noreferrer">play.rust-lang.org</a> only when you press Run tests.</span>
          </p>
        </div>
      </div>`;

    const bindClick = (id, fn) => {
      const el = document.getElementById(id);
      if (el) el.addEventListener('click', fn);
    };
    bindClick('btn-start', () => { location.hash = '#/projects/0.01'; });
    bindClick('btn-open-cmdk', () => openCommandPalette());
    bindClick('btn-open-offline', () => openOfflineModal());
    bindClick('btn-resume', () => { if (last) location.hash = `#/projects/${encodeURIComponent(last.code)}`; });
    bindClick('btn-browse-projects', () => {
      if (window.innerWidth <= 720) {
        setSidebarDrawer(true);
        return;
      }
      const input = document.getElementById('project-search');
      if (input) { input.focus(); if (input.select) input.select(); }
    });
    bindClick('btn-random', () => {
      const pick = randomProjectPick();
      if (pick) location.hash = `#/projects/${encodeURIComponent(pick.code)}`;
    });
    bindClick('btn-begin-sitting', () => {
      const minutes = SITTING_LENGTHS.includes(Number(state.prefs.sittingMinutes)) ? Number(state.prefs.sittingMinutes) : 40;
      beginSitting(minutes);
      renderWelcome();
    });
    bindClick('btn-end-sitting', () => finishSitting(false));
    bindClick('btn-open-ledger', openLedgerModal);
    bindClick('btn-open-ledger-2', openLedgerModal);
    ws.querySelectorAll('[data-ledger-open]').forEach((btn) => {
      btn.addEventListener('click', openLedgerModal);
    });
    ws.querySelectorAll('[data-sitting-min]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const minutes = Number(btn.dataset.sittingMin);
        if (!SITTING_LENGTHS.includes(minutes)) return;
        state.prefs.sittingMinutes = minutes;
        saveStore(LS.prefs, state.prefs);
        ws.querySelectorAll('[data-sitting-min]').forEach((pill) => {
          const on = Number(pill.dataset.sittingMin) === minutes;
          pill.classList.toggle('active', on);
          pill.setAttribute('aria-pressed', String(on));
        });
        const begin = document.getElementById('btn-begin-sitting');
        if (begin) begin.textContent = `Begin sitting · ${minutes}m`;
      });
    });
    ws.querySelectorAll('.plan-row[data-act]').forEach((row) => {
      row.addEventListener('click', () => noteSittingAct(row.dataset.act));
    });
    ws.querySelectorAll('[data-welcome-tier]').forEach((btn) => {
      btn.addEventListener('click', () => {
        state.filters.projectTier = btn.dataset.welcomeTier;
        renderTierPills();
        renderProjectList();
        if (window.innerWidth <= 720) {
          setSidebarDrawer(true);
        } else if (state.sidebarCollapsed) {
          state.sidebarCollapsed = false;
          applySidebarState();
        }
        const list = document.getElementById('project-list');
        if (list) list.scrollTop = 0;
      });
    });
  }

  function renderProjectWorkspace(meta, files) {
    state.currentProjectMeta = meta;
    state.lastMintedCode = null;
    if (!state.revealedHints.has(meta.code)) state.revealedHints.set(meta.code, 0);
    const ws = document.getElementById('workspace');
    if (!ws) return;
    const solved = !!state.solved[meta.code];
    const hasDraft = Object.prototype.hasOwnProperty.call(state.drafts, meta.code);
    const shouldOpenBrief = !!state.preserveBriefOpen || (!solved && !hasDraft);
    state.preserveBriefOpen = false;
    const headerSeal = state.ledger.seals[meta.code] || null;
    const t = tierInfo(meta.tier);
    const exercises = meta.exercises || [];
    const references = meta.references || [];
    const hints = meta.hints || [];
    const projectIndex = state.projects.findIndex((p) => p.code === meta.code);
    const prevProject = projectIndex > 0 ? state.projects[projectIndex - 1] : null;
    const nextProject = projectIndex >= 0 && projectIndex < state.projects.length - 1
      ? state.projects[projectIndex + 1] : null;

    ws.innerHTML = `
      <div class="project-header">
        <div class="ph-main">
          <button type="button" class="btn btn-ghost btn-sm sidebar-toggle" id="btn-sidebar-toggle" title="Hide project list">☰</button>
          <span class="code-chip">${esc(meta.code)}</span>
          <div class="ph-title-wrap">
            <h1>${esc(meta.title)}</h1>
            <div class="ph-meta">
              <span title="${esc(t.full)}">${esc(t.short)}</span>
              <span class="meta-sep">·</span>
              <span>${meta.test_count} tests</span>
              <span class="meta-sep">·</span>
              <span>${formatMs(meta.time_limit_ms)} budget</span>
              <span class="meta-sep">·</span>
              <span class="solved-tag ${solved ? 'solved' : ''}" data-solved-badge>${solved ? '✓ Solved' : 'Not solved'}</span>
              ${headerSeal ? `<span class="ph-seal" title="Field seal · ${esc(formatSealDate(headerSeal.sealedAt))}">${sealSvg(headerSeal, 22)}</span>` : ''}
            </div>
          </div>
        </div>
        <div class="ph-actions">
          <button type="button" class="btn btn-sm" id="btn-brief" title="Problem statement, concepts, exercises, and hints" aria-expanded="false" aria-controls="brief-drawer">Problem brief &amp; hints</button>
          <div class="menu-wrap">
            <button type="button" class="btn btn-sm btn-icon" id="btn-more" title="More actions" aria-haspopup="menu" aria-expanded="false">⋯</button>
            <div class="menu" id="more-menu" hidden>
              <button type="button" class="menu-item" id="menu-reset">Reset to template</button>
              <button type="button" class="menu-item" id="menu-solution">Load reference solution</button>
              <button type="button" class="menu-item" id="menu-copy">Copy code</button>
            </div>
          </div>
          <button type="button" class="btn btn-primary btn-sm" id="btn-run">Run tests</button>
        </div>
      </div>
      <div class="editor-stage">
        <div class="editor-wrap"><div id="editor"></div></div>
        <div class="editor-statusbar">
          <span id="save-state">Saved locally</span>
          <span class="statusbar-hint"><kbd>Ctrl</kbd>/<kbd>⌘</kbd>+<kbd>Enter</kbd> run tests</span>
        </div>
        <div class="output-panel" id="output-panel" hidden></div>
      </div>
      <div class="drawer-backdrop" id="brief-backdrop"></div>
      <aside class="brief-drawer" id="brief-drawer" aria-hidden="true" aria-label="Project brief and hints">
        <div class="drawer-head">
          <div>
            <div class="drawer-kicker">${esc(meta.code)} · ${esc(t.full)}</div>
            <div class="drawer-title">${esc(meta.title)}</div>
          </div>
          <button type="button" class="btn btn-ghost btn-sm" id="btn-brief-close" title="Close problem brief" aria-label="Close problem brief">✕</button>
        </div>
        <div class="drawer-body">
          <p class="brief-summary">${esc(meta.summary)}</p>
          <details class="brief-acc" open>
            <summary>Approach &amp; concepts</summary>
            <div class="acc-body">
              <div class="brief-section">
                <h4>Concepts</h4>
                <div class="inline-md">${mdInline(meta.concepts)}</div>
              </div>
              <div class="brief-section">
                <h4>Architecture blueprint</h4>
                <div class="inline-md">${mdInline(meta.architecture)}</div>
              </div>
            </div>
          </details>
          <details class="brief-acc">
            <summary>Exercises <span class="acc-count">${exercises.length}</span></summary>
            <div class="acc-body">
              ${exercises.length
                ? `<ol class="exercise-list">${exercises.map((ex) => `<li><span class="inline-md">${mdInline(ex)}</span></li>`).join('')}</ol>`
                : '<div class="empty-acc">No exercises listed.</div>'}
            </div>
          </details>
          <details class="brief-acc">
            <summary>Hints <span class="acc-count">${hints.length}</span></summary>
            <div class="acc-body">
              <div class="hints-box" id="hints-box"></div>
            </div>
          </details>
          <details class="brief-acc">
            <summary>References <span class="acc-count">${references.length}</span></summary>
            <div class="acc-body">
              ${references.length
                ? `<ul class="ref-list">${references.map((r) => `<li>${linkifyRef(r)}</li>`).join('')}</ul>`
                : '<div class="empty-acc">No references listed.</div>'}
            </div>
          </details>
          <details class="brief-acc">
            <summary>Stack &amp; details</summary>
            <div class="acc-body">
              <div class="brief-section">
                <h4>Stack</h4>
                <div class="inline-md">${mdInline(meta.stack)}</div>
              </div>
              <div class="brief-section">
                <h4>${esc(meta.stretch_label || 'Stretch')}</h4>
                <div class="inline-md">${mdInline(meta.stretch)}</div>
              </div>
              <div class="brief-section">
                <h4>Submission path</h4>
                <div class="mono" style="font-size:11px;color:var(--muted);overflow-wrap:anywhere">submissions/catalogue/${esc(meta.submission)}</div>
              </div>
              ${meta.sub_tier ? `<div class="brief-section"><h4>Sub-tier</h4><div class="inline-md">${esc(meta.sub_tier)}</div></div>` : ''}
            </div>
          </details>
        </div>
        <div class="drawer-foot">
          ${prevProject
            ? `<a class="drawer-prev" href="#/projects/${encodeURIComponent(prevProject.code)}"><span class="drawer-nav-label">← Previous</span><span class="drawer-nav-title">${esc(prevProject.code)} · ${esc(prevProject.title)}</span></a>`
            : '<span></span>'}
          ${nextProject
            ? `<a class="drawer-next" href="#/projects/${encodeURIComponent(nextProject.code)}"><span class="drawer-nav-label">Next →</span><span class="drawer-nav-title">${esc(nextProject.code)} · ${esc(nextProject.title)}</span></a>`
            : ''}
        </div>
      </aside>`;

    renderHints(meta);
    initEditor(meta, files);
    applySidebarState();
    setBriefOpen(shouldOpenBrief);
    renderOutput(meta.code);
    updateRunButton(meta.code);

    document.getElementById('btn-sidebar-toggle').addEventListener('click', () => {
      state.sidebarCollapsed = !state.sidebarCollapsed;
      applySidebarState();
      refreshEditor();
    });
    document.getElementById('btn-brief').addEventListener('click', () => setBriefOpen(!state.briefOpen));
    document.getElementById('btn-brief-close').addEventListener('click', () => setBriefOpen(false));
    document.getElementById('brief-backdrop').addEventListener('click', () => setBriefOpen(false));

    const moreBtn = document.getElementById('btn-more');
    const moreMenu = document.getElementById('more-menu');
    moreBtn.addEventListener('click', (e) => {
      e.stopPropagation();
      const willOpen = moreMenu.hidden;
      closeMoreMenu();
      moreMenu.hidden = !willOpen;
      moreBtn.setAttribute('aria-expanded', String(willOpen));
    });
    moreMenu.addEventListener('click', (e) => e.stopPropagation());

    const bindMenuAction = (id, fn) => {
      const el = document.getElementById(id);
      if (el) el.addEventListener('click', () => {
        closeMoreMenu();
        fn();
      });
    };

    bindMenuAction('menu-reset', () => {
      const cm = state.editor;
      if (!cm) return;
      if (cm.getValue() !== files.template && !confirm('Reset the editor to the starter template? Your current draft for this project will be replaced.')) return;
      cm.setValue(files.template);
      state.drafts[meta.code] = files.template;
      saveStore(LS.drafts, state.drafts);
      setSaveState('Template restored');
      refreshEditor();
      toast('Editor reset to starter template', 'success');
    });
    bindMenuAction('menu-solution', () => {
      const cm = state.editor;
      if (!cm) return;
      const current = cm.getValue();
      if (current !== files.template && current !== files.solution && !confirm('Load the reference solution into the editor? This replaces your current draft.')) return;
      cm.setValue(files.solution);
      state.drafts[meta.code] = files.solution;
      saveStore(LS.drafts, state.drafts);
      setSaveState('Reference solution loaded');
      refreshEditor();
      toast('Reference solution loaded', 'success');
    });
    bindMenuAction('menu-copy', () => {
      const cm = state.editor;
      if (!cm) return;
      const text = cm.getValue();
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(text).then(() => toast('Code copied to clipboard', 'success')).catch(() => toast('Could not copy code', 'error'));
      } else {
        toast('Clipboard is unavailable in this browser', 'error');
      }
    });
    document.getElementById('btn-run').addEventListener('click', runCurrentTests);
  }

  function closeMoreMenu() {
    const menu = document.getElementById('more-menu');
    if (menu) menu.hidden = true;
    const btn = document.getElementById('btn-more');
    if (btn) btn.setAttribute('aria-expanded', 'false');
  }

  function setBriefOpen(open) {
    const wasOpen = state.briefOpen;
    state.briefOpen = !!open;
    const drawer = document.getElementById('brief-drawer');
    const backdrop = document.getElementById('brief-backdrop');
    const btn = document.getElementById('btn-brief');
    if (drawer) {
      drawer.classList.toggle('open', state.briefOpen);
      drawer.setAttribute('aria-hidden', String(!state.briefOpen));
    }
    if (backdrop) backdrop.classList.toggle('open', state.briefOpen);
    if (btn) {
      btn.classList.toggle('active', state.briefOpen);
      btn.setAttribute('aria-expanded', String(state.briefOpen));
    }
    if (state.briefOpen && !wasOpen) {
      state.briefOpener = document.activeElement;
      const closeBtn = drawer && drawer.querySelector('#btn-brief-close');
      if (closeBtn) setTimeout(() => { if (state.briefOpen && closeBtn.isConnected) closeBtn.focus({ preventScroll: true }); }, 0);
    } else if (!state.briefOpen && wasOpen) {
      const saved = state.briefOpener;
      const opener = (saved && saved !== document.body && saved.isConnected) ? saved : document.getElementById('btn-brief');
      state.briefOpener = null;
      if (opener && opener.isConnected && typeof opener.focus === 'function') opener.focus({ preventScroll: true });
    }
  }

  function setSaveState(text) {
    const el = document.getElementById('save-state');
    if (el) el.textContent = text;
  }

  function initEditor(meta, files) {
    const container = document.getElementById('editor');
    if (!container) return;
    const hasDraft = Object.prototype.hasOwnProperty.call(state.drafts, meta.code);
    const initial = hasDraft ? state.drafts[meta.code] : files.template;
    state.editor = CodeMirror(container, {
      value: initial,
      mode: 'rust',
      theme: 'rust-dark',
      lineNumbers: true,
      tabSize: 4,
      indentUnit: 4,
      indentWithTabs: false,
      matchBrackets: true,
      autoCloseBrackets: true,
      styleActiveLine: true,
      lineWrapping: false,
      viewportMargin: 20,
      scrollbarStyle: 'native',
      extraKeys: {
        Tab: (cm) => {
          if (cm.somethingSelected()) cm.indentMore();
          else cm.replaceSelection('    ', 'end');
        },
        'Shift-Tab': 'indentLess',
        'Ctrl-Enter': () => runCurrentTests(),
        'Cmd-Enter': () => runCurrentTests(),
      },
    });
    const cm = state.editor;
    setSaveState(hasDraft && initial !== files.template ? 'Draft restored' : 'Saved locally');
    refreshEditor();

    cm.on('change', () => {
      const code = state.currentProjectMeta && state.currentProjectMeta.code;
      if (!code || state.editor !== cm) return;
      state.drafts[code] = cm.getValue();
      setSaveState('Saving…');
      if (state.draftSaveTimer) clearTimeout(state.draftSaveTimer);
      state.draftSaveTimer = setTimeout(() => {
        state.draftSaveTimer = null;
        const ok = saveStore(LS.drafts, state.drafts);
        if (state.currentProjectMeta && state.currentProjectMeta.code === code) {
          setSaveState(ok ? 'Saved locally' : 'Draft storage full');
        }
      }, 250);
    });
  }

  function renderHints(meta) {
    const box = document.getElementById('hints-box');
    if (!box) return;
    const hints = meta.hints || [];
    const total = hints.length;
    const count = Math.max(0, Math.min(state.revealedHints.get(meta.code) || 0, total));
    let html = '';
    for (let i = 0; i < count; i += 1) {
      html += `<div class="hint-card"><span class="hint-label">Hint ${i + 1} of ${total}</span><span class="inline-md">${mdInline(hints[i])}</span></div>`;
    }
    if (count < total) {
      html += `<div class="hint-actions"><button type="button" class="btn btn-sm outline-accent" id="btn-next-hint">Reveal hint ${count + 1} of ${total}</button><span class="faint" style="font-size:11px">Try it before peeking</span></div>`;
    } else if (total > 0) {
      html += `<div class="hint-actions"><span class="faint" style="font-size:11px">All hints revealed.</span><button type="button" class="btn btn-ghost btn-sm" id="btn-hide-hints">Hide hints</button></div>`;
    }
    box.innerHTML = html || '<p class="faint">No hints for this project.</p>';
    const next = document.getElementById('btn-next-hint');
    if (next) next.addEventListener('click', () => {
      state.revealedHints.set(meta.code, count + 1);
      renderHints(meta);
    });
    const hide = document.getElementById('btn-hide-hints');
    if (hide) hide.addEventListener('click', () => {
      state.revealedHints.set(meta.code, 0);
      renderHints(meta);
    });
  }

  // ------------------------------------------------------- run tests / output
  function updateRunButton(code) {
    if (!state.currentProjectMeta || state.currentProjectMeta.code !== code) return;
    const btn = document.getElementById('btn-run');
    if (!btn) return;
    const running = !!(state.runStates.get(code) && state.runStates.get(code).status === 'running');
    btn.disabled = running;
    btn.innerHTML = running ? '<span class="run-spinner"></span> Running…' : 'Run tests';
  }

  async function runCurrentTests() {
    const meta = state.currentProjectMeta;
    const cm = state.editor;
    if (!meta || !cm) return;
    const code = meta.code;
    const existing = state.runStates.get(code);
    if (existing && existing.status === 'running') return;
    const source = cm.getValue();
    noteSittingAct('build');
    state.outputCollapsed.delete(code);
    state.runStates.set(code, { status: 'running', testCount: meta.test_count });
    updateRunButton(code);
    renderOutput(code);

    const controller = typeof AbortController !== 'undefined' ? new AbortController() : null;
    const timeoutId = controller ? setTimeout(() => controller.abort(), 30000) : null;
    try {
      const harness = wasmCall({ action: 'harness', code, source });
      const started = performance.now();
      const response = await fetch(PLAYGROUND_URL, {
        method: 'POST',
        credentials: 'omit',
        referrerPolicy: 'no-referrer',
        signal: controller ? controller.signal : undefined,
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          channel: 'stable',
          mode: 'release',
          edition: harness.edition || '2021',
          crateType: 'bin',
          tests: true,
          backtrace: false,
          code: harness.source,
        }),
      });
      const elapsedMs = Math.round(performance.now() - started);
      if (!response.ok) {
        const text = await response.text().catch(() => '');
        throw new Error(`Rust Playground returned HTTP ${response.status}${text ? `: ${text.slice(0, 240)}` : ''}`);
      }
      const data = await response.json();
      const result = interpretPlayground(data, harness.test_count, elapsedMs);
      state.runStates.set(code, result);
      if (result.status === 'passed') markSolved(code);
    } catch (err) {
      const aborted = err && (err.name === 'AbortError' || /aborted|abort/i.test(String(err.message || '')));
      state.runStates.set(code, {
        status: 'error',
        message: aborted
          ? 'Test run timed out after 30 seconds — check your connection and try again.'
          : String(err && err.message ? err.message : err),
        testCount: meta.test_count,
      });
    } finally {
      if (timeoutId) clearTimeout(timeoutId);
    }
    updateRunButton(code);
    if (state.currentProjectMeta && state.currentProjectMeta.code === code) renderOutput(code);
  }

  function interpretPlayground(data, testCount, elapsedMs) {
    const stdout = String(data && data.stdout ? data.stdout : '');
    const stderr = String(data && data.stderr ? data.stderr : '');
    const tests = [];
    stdout.split(/\r?\n/).forEach((line) => {
      const m = line.match(/^test (.+?) \.\.\. (ok|FAILED|ignored)\b/);
      if (m) {
        tests.push({
          name: m[1].replace(/^__catalogue_grader_tests::/, ''),
          status: m[2],
        });
      }
    });
    let passed = tests.filter((t) => t.status === 'ok').length;
    let failed = tests.filter((t) => t.status === 'FAILED').length;
    let ignored = tests.filter((t) => t.status === 'ignored').length;
    const summary = stdout.match(/test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored/);
    const summaryFound = !!summary;
    if (summary) {
      passed = Number(summary[2]);
      failed = Number(summary[3]);
      ignored = Number(summary[4]);
    }
    let status;
    if (data && data.success === true && failed === 0 && passed > 0) status = 'passed';
    else if (tests.length > 0 || summaryFound) status = 'failed';
    else status = 'compile_error';
    return {
      status,
      passed,
      failed,
      ignored,
      tests,
      stdout,
      stderr,
      message: data && data.exitDetail ? String(data.exitDetail) : '',
      elapsedMs,
      testCount,
    };
  }

  function markSolved(code) {
    let changed = false;
    if (!state.solved[code]) {
      state.solved[code] = new Date().toISOString();
      changed = true;
      saveStore(LS.solved, state.solved);
    }
    const { seal, isNew } = mintSeal(code);
    state.lastMintedCode = isNew ? code : null;
    updateTopProgress();
    if (changed) {
      document.querySelectorAll('.project-item').forEach((el) => {
        if (el.dataset.code === code) {
          el.classList.add('solved');
          const check = el.querySelector('.item-check');
          if (check) check.textContent = '✓';
        }
      });
      if (document.querySelector('.welcome')) renderWelcome();
    }
    if (isNew) toast(`Seal minted · ${seal.code} added to your ledger`, 'success');
    if (state.currentProjectMeta && state.currentProjectMeta.code === code) {
      const badge = document.querySelector('[data-solved-badge]');
      if (badge) {
        badge.className = 'solved-tag solved';
        badge.textContent = '✓ Solved';
      }
      const meta = document.querySelector('.ph-meta');
      if (meta && !meta.querySelector('.ph-seal')) {
        const holder = document.createElement('span');
        holder.className = 'ph-seal';
        holder.title = `Field seal · ${formatSealDate(seal.sealedAt)}`;
        holder.innerHTML = sealSvg(seal, 22);
        meta.appendChild(holder);
      }
    }
  }

  function renderOutput(code) {
    const panel = document.getElementById('output-panel');
    if (!panel) return;
    const run = state.runStates.get(code);
    if (!run) {
      panel.hidden = true;
      panel.innerHTML = '';
      panel.classList.remove('collapsed');
      refreshEditor();
      return;
    }

    panel.hidden = false;
    const collapsed = state.outputCollapsed.has(code) && run.status !== 'running';
    panel.classList.toggle('collapsed', collapsed);
    const headStart = `<div class="output-head"><span class="output-head-title">Tests</span>`;
    const controls = run.status === 'running'
      ? ''
      : `<div class="output-actions"><button type="button" class="btn btn-ghost btn-sm" id="btn-toggle-output" title="${collapsed ? 'Show test output' : 'Hide test output'}">${collapsed ? 'Show' : 'Hide'}</button>${collapsed ? '' : '<button type="button" class="btn btn-ghost btn-sm" id="btn-clear-output">Clear</button>'}</div>`;

    if (run.status === 'running') {
      panel.innerHTML = `${headStart}<span class="status-pill running"><span class="run-spinner"></span> running</span><span class="output-meta">sending to Rust Playground…</span>${controls}</div>
        <div class="output-body"><div class="output-hint">Building your solution + hidden tests in <strong>release</strong> mode. This usually takes 2–4 seconds.</div></div>`;
      bindOutputActions(code);
      refreshEditor();
      return;
    }

    if (run.status === 'error') {
      panel.innerHTML = `${headStart}<span class="status-pill error">request failed</span>${controls}</div>
        <div class="output-body">
          <div class="output-hint">Could not run tests. Check your network connection or try again.</div>
          <pre class="output-pre stderr">${esc(run.message || 'Unknown error')}</pre>
        </div>`;
      bindOutputActions(code);
      refreshEditor();
      return;
    }

    if (run.status === 'compile_error') {
      const text = [run.stderr, run.stdout].filter(Boolean).join('\n').trim() || run.message || 'Compilation failed without diagnostics.';
      panel.innerHTML = `${headStart}<span class="status-pill compile_error">compile error</span><span class="output-meta">${esc(formatMs(run.elapsedMs || 0))}</span>${controls}</div>
        <div class="output-body">
          <div class="output-hint">The combined harness did not compile. Check the signatures and type errors below — and make sure your code matches the starter template.</div>
          <pre class="output-pre stderr">${esc(text)}</pre>
        </div>`;
      bindOutputActions(code);
      refreshEditor();
      return;
    }

    const passed = run.passed || 0;
    const failed = run.failed || 0;
    const total = passed + failed + (run.ignored || 0);
    const isPassed = run.status === 'passed';
    const pill = isPassed
      ? `<span class="status-pill passed">✓ all tests passed</span>`
      : `<span class="status-pill failed">✕ ${failed} failed · ${passed} passed</span>`;
    const metaText = `${passed}/${total || run.testCount} tests · ${esc(formatMs(run.elapsedMs || 0))}`;
    const testRows = (run.tests || []).length
      ? `<div class="test-list">${run.tests.map((t) => {
          const cls = t.status === 'ok' ? 'ok' : t.status === 'FAILED' ? 'failed' : 'ignored';
          const icon = t.status === 'ok' ? '✓' : t.status === 'FAILED' ? '✕' : '•';
          return `<div class="test-row ${cls}"><span class="t-icon">${icon}</span><span class="t-name">${esc(t.name)}</span></div>`;
        }).join('')}</div>`
      : '';
    const rawOut = [run.stderr, run.stdout].filter(Boolean).join('\n').trim();
    const rawDetails = rawOut
      ? `<details class="raw-details" ${isPassed ? '' : 'open'}><summary>${isPassed ? 'Show compiler output' : 'Show raw output'}</summary><pre class="output-pre">${esc(rawOut)}</pre></details>`
      : '';
    const projectIndex = state.projects.findIndex((p) => p.code === code);
    const nextAfter = projectIndex >= 0 ? state.projects[projectIndex + 1] : null;
    const nextLink = nextAfter
      ? ` <a class="inline-link" href="#/projects/${encodeURIComponent(nextAfter.code)}">Next: ${esc(nextAfter.code)} ${esc(nextAfter.title)} →</a>`
      : '';
    const seal = isPassed ? state.ledger.seals[code] : null;
    const sealCard = seal
      ? `<div class="seal-minted ${state.lastMintedCode === code ? 'is-new' : ''}">
          ${sealSvg(seal, 84)}
          <div class="seal-minted-copy">
            <div class="seal-minted-kicker">${state.lastMintedCode === code ? 'New seal · Field ledger' : 'Field seal'}</div>
            <strong>${esc(seal.title)}</strong>
            <span>${esc(seal.code)} · ${Number(seal.tests) || 0} tests passed${seal.elapsedMs ? ` · ${esc(formatMs(seal.elapsedMs))}` : ''} · stamped ${esc(formatSealDate(seal.sealedAt))}</span>
          </div>
        </div>`
      : '';
    const successNote = isPassed
      ? `<div class="output-hint">Nice — all hidden tests passed. This project is marked <strong>solved</strong> in your browser.${nextLink}</div>${sealCard}`
      : `<div class="output-hint">Some tests failed. Read the assertion output below, open <strong>Brief &amp; hints</strong> for a nudge, and run again.</div>`;
    panel.innerHTML = `${headStart}${pill}<span class="output-meta">${metaText}</span>${controls}</div>
      <div class="output-body">
        ${successNote}
        ${testRows}
        ${rawDetails}
      </div>`;
    bindOutputActions(code);
    refreshEditor();
  }

  function bindOutputActions(code) {
    const toggle = document.getElementById('btn-toggle-output');
    if (toggle) toggle.addEventListener('click', () => {
      if (state.outputCollapsed.has(code)) state.outputCollapsed.delete(code);
      else state.outputCollapsed.add(code);
      renderOutput(code);
    });
    const clear = document.getElementById('btn-clear-output');
    if (clear) clear.addEventListener('click', () => {
      state.runStates.delete(code);
      state.outputCollapsed.delete(code);
      renderOutput(code);
    });
  }

  // ---------------------------------------------------------------- primers
  function buildPrimersShell() {
    document.getElementById('view-root').innerHTML = `
      <div class="primers-layout">
        <aside class="sidebar" aria-label="Primer library and filters">
          <div class="sidebar-head">
            <div class="sidebar-title-row">
              <span class="sidebar-title">Primer Library</span>
              <span class="sidebar-sub" id="article-count-label">${state.articles.length} articles</span>
            </div>
            <div class="search-wrap">
              <input id="article-search" class="input" type="search" placeholder="Search primers & deep dives…" aria-label="Search primers and articles" autocomplete="off" spellcheck="false">
              <button class="search-clear" id="article-search-clear" type="button" title="Clear search" aria-label="Clear primer search" hidden>×</button>
            </div>
            <select id="article-cat-select" class="select" aria-label="Filter articles by category"></select>
          </div>
          <div class="sidebar-list" id="article-list"></div>
        </aside>
        <section class="reader" id="reader"></section>
      </div>`;
    state.mounted = 'primers';

    const input = document.getElementById('article-search');
    const clear = document.getElementById('article-search-clear');
    input.value = state.filters.articleQuery;
    syncClearButton(input, clear);
    const refresh = () => {
      renderArticleCats();
      renderArticleList();
      if (!state.selectedArticleId) renderActiveArticle();
    };
    input.addEventListener('input', () => {
      state.filters.articleQuery = input.value;
      syncClearButton(input, clear);
      refresh();
    });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') {
        input.value = '';
        state.filters.articleQuery = '';
        syncClearButton(input, clear);
        refresh();
      }
    });
    clear.addEventListener('click', () => {
      input.value = '';
      state.filters.articleQuery = '';
      syncClearButton(input, clear);
      input.focus();
      refresh();
    });
    const catSelect = document.getElementById('article-cat-select');
    catSelect.addEventListener('change', () => {
      state.filters.articleCategory = catSelect.value;
      const matches = filteredArticles();
      if (matches.length) {
        const stillVisible = matches.some((a) => a.id === state.selectedArticleId);
        if (!stillVisible) {
          state.selectedArticleId = matches[0].id;
          history.replaceState(null, '', `#/primers/${encodeURIComponent(matches[0].id)}`);
        }
      }
      renderArticleList();
      renderActiveArticle();
    });
    document.getElementById('article-list').addEventListener('click', (e) => {
      const btn = e.target.closest('.article-item');
      if (!btn) return;
      location.hash = `#/primers/${encodeURIComponent(btn.dataset.id)}`;
    });
  }

  function filteredArticles() {
    const q = state.filters.articleQuery.trim().toLowerCase();
    const cat = state.filters.articleCategory;
    return state.articles.filter((a) => {
      if (cat !== 'all' && a.category !== cat) return false;
      if (!q) return true;
      return [a.title, a.subtitle, a.category, (a.tags || []).join(' '), a.content]
        .some((field) => String(field).toLowerCase().includes(q));
    });
  }

  function renderArticleCats() {
    const el = document.getElementById('article-cat-select');
    if (!el) return;
    const cats = state.articleCategories && state.articleCategories.length ? state.articleCategories : ['all', 'primers', 'leetcode', 'puzzles', 'cs-theory', 'systems', 'rust'];
    el.innerHTML = cats.map((cat) => {
      const count = cat === 'all' ? state.articles.length : state.articles.filter((a) => a.category === cat).length;
      return `<option value="${esc(cat)}">${esc(ARTICLE_CATS[cat] || cat)} · ${count}</option>`;
    }).join('');
    el.value = state.filters.articleCategory;
  }

  function activeArticle() {
    if (state.selectedArticleId && state.articlesById.has(state.selectedArticleId)) return state.articlesById.get(state.selectedArticleId);
    const matches = filteredArticles();
    return matches[0] || null;
  }

  function renderArticleList() {
    const el = document.getElementById('article-list');
    if (!el) return;
    const matches = filteredArticles();
    const label = document.getElementById('article-count-label');
    if (label) label.textContent = (`${matches.length} of ${state.articles.length}`).replace(' of ', ' / ');
    if (!matches.length) {
      el.innerHTML = `<div class="empty-state"><strong>No articles found</strong><span>Try a different search or category.</span></div>`;
      return;
    }
    const active = activeArticle();
    el.innerHTML = matches.map((a) => {
      const isActive = active && active.id === a.id;
      const isRead = !!state.read[a.id];
      return `<button type="button" class="article-item ${isActive ? 'active' : ''} ${isRead ? 'read' : ''}" data-id="${esc(a.id)}">
        <span class="a-top"><span class="a-cat">${esc(ARTICLE_CATS[a.category] || a.category)}</span><span>·</span><span>${a.est_minutes} min</span><span class="a-read">${isRead ? '✓' : ''}</span></span>
        <span class="a-title">${esc(a.title)}</span>
      </button>`;
    }).join('');
  }

  function renderActiveArticle() {
    const reader = document.getElementById('reader');
    if (!reader) return;
    const article = activeArticle();
    if (!article) {
      reader.innerHTML = `<div class="empty-state"><strong>No article selected</strong><span>Try clearing the search or choosing another category.</span></div>`;
      return;
    }
    renderArticle(article);
  }

  function slugifyHeading(text, index) {
    const base = String(text || '')
      .toLowerCase()
      .replace(/[^a-z0-9\s-]/g, '')
      .trim()
      .replace(/\s+/g, '-')
      .replace(/-+/g, '-')
      .slice(0, 48)
      .replace(/^-|-$/g, '');
    return `${base || 'section'}-${index}`;
  }

  function buildArticleToc(body) {
    const headings = Array.from(body.querySelectorAll('h2, h3'));
    if (headings.length < 2) return { list: '', headings: [] };
    const items = headings.map((heading, index) => {
      const id = slugifyHeading(heading.textContent, index);
      heading.id = id;
      return {
        id,
        level: heading.tagName === 'H3' ? 3 : 2,
        text: heading.textContent.trim(),
      };
    });
    const list = items.map((item) =>
      `<button type="button" class="toc-link toc-l${item.level}" data-target="${esc(item.id)}">${esc(item.text)}</button>`).join('');
    return { list, headings: items };
  }

  function attachArticleScrollSpy(reader, body, headings) {
    if (state.articleScrollCleanup) {
      state.articleScrollCleanup();
      state.articleScrollCleanup = null;
    }
    const links = Array.from(reader.querySelectorAll('.toc-link'));
    const elements = headings.map((h) => document.getElementById(h.id)).filter(Boolean);
    const progressBar = document.getElementById('reading-progress-bar');
    const progressLabel = document.getElementById('reader-progress-label');
    const sync = () => {
      const containerScrolls = reader.scrollHeight > reader.clientHeight + 4;
      const maxScroll = containerScrolls ? reader.scrollHeight - reader.clientHeight : 0;
      const scrolled = containerScrolls ? reader.scrollTop : (window.scrollY || 0);
      let pct;
      if (containerScrolls) {
        pct = maxScroll > 0 ? Math.min(100, Math.max(0, (scrolled / maxScroll) * 100)) : 100;
      } else {
        const docMax = document.documentElement.scrollHeight - window.innerHeight;
        pct = docMax > 0 ? Math.min(100, Math.max(0, (scrolled / docMax) * 100)) : 100;
      }
      if (progressBar) progressBar.style.width = `${pct.toFixed(1)}%`;
      if (progressLabel) progressLabel.textContent = `${Math.round(pct)}%`;
      if (!elements.length) return;
      const threshold = (containerScrolls ? reader.getBoundingClientRect().top : 0) + 140;
      let activeId = elements[0].id;
      for (const el of elements) {
        if (el.getBoundingClientRect().top <= threshold) activeId = el.id;
        else break;
      }
      const atBottom = containerScrolls
        ? reader.scrollTop + reader.clientHeight >= reader.scrollHeight - 12
        : window.innerHeight + window.scrollY >= document.documentElement.scrollHeight - 12;
      if (atBottom) activeId = elements[elements.length - 1].id;
      links.forEach((link) => link.classList.toggle('active', link.dataset.target === activeId));
    };
    const handler = () => sync();
    reader.addEventListener('scroll', handler, { passive: true });
    window.addEventListener('scroll', handler, { passive: true });
    window.addEventListener('resize', handler);
    state.articleScrollCleanup = () => {
      reader.removeEventListener('scroll', handler);
      window.removeEventListener('scroll', handler);
      window.removeEventListener('resize', handler);
    };
    const reduceMotion = !!(window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches);
    links.forEach((link) => {
      link.addEventListener('click', () => {
        const target = document.getElementById(link.dataset.target);
        if (!target) return;
        const details = link.closest('details');
        const scrollToTarget = () => target.scrollIntoView({ behavior: reduceMotion ? 'auto' : 'smooth', block: 'start' });
        if (details && details.open) {
          details.open = false;
          requestAnimationFrame(scrollToTarget);
        } else {
          scrollToTarget();
        }
      });
    });
    requestAnimationFrame(sync);
    sync();
  }

  function renderArticle(article) {
    const reader = document.getElementById('reader');
    if (!reader) return;
    const catLabel = ARTICLE_CATS[article.category] || article.category;
    const articleIndex = state.articles.findIndex((a) => a.id === article.id);
    const prev = articleIndex > 0 ? state.articles[articleIndex - 1] : null;
    const next = articleIndex >= 0 && articleIndex < state.articles.length - 1
      ? state.articles[articleIndex + 1] : null;
    const isRead = !!state.read[article.id];
    const scalePct = Math.round(state.prefs.readerScale * 100);
    reader.innerHTML = `
      <div class="reader-progress-track" aria-hidden="true"><i id="reading-progress-bar"></i></div>
      <div class="reader-inner">
        <div class="reader-head">
          <div class="r-kicker">
            <span class="badge violet">${esc(catLabel)}</span>
            <span>${article.est_minutes} min read</span>
            <span>·</span>
            <span>${article.line_count} lines</span>
            <span class="reader-progress-label"><span id="reader-progress-label">0%</span> read</span>
            <span class="reader-font-controls" role="group" aria-label="Article text size">
              <button type="button" class="reader-font-btn" id="reader-font-dec" title="Smaller text ([)" aria-label="Decrease article text size">A−</button>
              <span class="reader-font-value" id="reader-scale-label">${scalePct}%</span>
              <button type="button" class="reader-font-btn" id="reader-font-inc" title="Larger text (])" aria-label="Increase article text size">A+</button>
            </span>
            <button type="button" class="btn btn-sm read-toggle ${isRead ? 'active' : ''}" id="btn-mark-read" aria-pressed="${isRead}">${isRead ? '✓ Read' : 'Mark as read'}</button>
          </div>
          <h1>${esc(article.title)}</h1>
          <p class="r-sub">${esc(article.subtitle)}</p>
          <div class="tag-row">${(article.tags || []).map((tag) => `<span class="tag">${esc(tag)}</span>`).join('')}</div>
        </div>
        <div id="reader-toc-inline"></div>
        <div class="reader-grid" id="reader-grid">
          <article class="md-body" id="article-body"></article>
          <aside class="article-toc" id="reader-toc-aside" aria-label="On this page"></aside>
        </div>
        <nav class="reader-pager" aria-label="More primers">
          ${prev
            ? `<a class="pager-link prev" href="#/primers/${encodeURIComponent(prev.id)}"><span class="pager-label">← Previous</span><span class="pager-title">${esc(prev.title)}</span></a>`
            : '<span class="pager-spacer"></span>'}
          ${next
            ? `<a class="pager-link next" href="#/primers/${encodeURIComponent(next.id)}"><span class="pager-label">Next →</span><span class="pager-title">${esc(next.title)}</span></a>`
            : ''}
        </nav>
      </div>`;
    const body = document.getElementById('article-body');
    if (body) {
      body.innerHTML = mdBlock(article.content);
      enhanceMarkdown(body);
      const toc = buildArticleToc(body);
      const inlineHost = document.getElementById('reader-toc-inline');
      const asideHost = document.getElementById('reader-toc-aside');
      if (toc.headings.length) {
        if (inlineHost) {
          inlineHost.innerHTML = `<details class="toc-inline">
            <summary>On this page <span>${toc.headings.length} sections</span></summary>
            <nav class="toc-list">${toc.list}</nav>
          </details>`;
        }
        if (asideHost) {
          asideHost.innerHTML = `<div class="toc-title">On this page</div><nav class="toc-list">${toc.list}</nav>`;
        }
      } else {
        if (inlineHost) inlineHost.hidden = true;
        if (asideHost) asideHost.hidden = true;
        const grid = document.getElementById('reader-grid');
        if (grid) grid.classList.add('no-toc');
      }
      attachArticleScrollSpy(reader, body, toc.headings);
    }
    const fontDec = document.getElementById('reader-font-dec');
    const fontInc = document.getElementById('reader-font-inc');
    if (fontDec) fontDec.addEventListener('click', () => setReaderScale(state.prefs.readerScale - 0.05));
    if (fontInc) fontInc.addEventListener('click', () => setReaderScale(state.prefs.readerScale + 0.05));
    const readBtn = document.getElementById('btn-mark-read');
    if (readBtn) {
      readBtn.addEventListener('click', () => {
        const nowRead = !state.read[article.id];
        if (nowRead) {
          state.read[article.id] = new Date().toISOString();
          noteSittingAct('read');
        }
        else delete state.read[article.id];
        saveStore(LS.read, state.read);
        readBtn.classList.toggle('active', nowRead);
        readBtn.setAttribute('aria-pressed', String(nowRead));
        readBtn.textContent = nowRead ? '✓ Read' : 'Mark as read';
        renderArticleList();
        toast(nowRead ? 'Marked as read' : 'Marked as unread', nowRead ? 'success' : '');
      });
    }
    reader.scrollTop = 0;
    window.scrollTo(0, 0);
    const progressBar = document.getElementById('reading-progress-bar');
    const progressLabel = document.getElementById('reader-progress-label');
    if (progressBar) progressBar.style.width = '0%';
    if (progressLabel) progressLabel.textContent = '0%';
  }

  function showPrimers() {
    if (state.mounted !== 'primers') buildPrimersShell();
    renderArticleCats();
    renderArticleList();
    renderActiveArticle();
  }

  // ------------------------------------------------------------------ study
  const STUDY_INTERVALS = {
    againMs: 10 * 60 * 1000,
    hardFirst: 1,
    goodFirst: 1,
    goodSecond: 3,
    easyFirst: 3,
    matureInterval: 21,
  };

  function buildStudyShell() {
    document.getElementById('view-root').innerHTML = `
      <div class="study-layout">
        <aside class="sidebar" aria-label="Study decks">
          <div class="sidebar-head">
            <div class="sidebar-title-row">
              <span class="sidebar-title">Study Decks</span>
              <span class="sidebar-sub">Spaced recall</span>
            </div>
            <div class="faint" style="font-size:11.5px">SM-2 scheduling, due queues, weak-card drills and a full card browser — saved locally.</div>
          </div>
          <div class="sidebar-list">
            <div id="bank-list"></div>
            <div id="study-stats"></div>
          </div>
        </aside>
        <section class="study-main" id="study-main"></section>
      </div>`;
    state.mounted = 'study';
    document.getElementById('bank-list').addEventListener('click', (e) => {
      const btn = e.target.closest('[data-bank]');
      if (!btn) return;
      const id = btn.dataset.bank;
      if (id === '__overview') {
        if (state.selectedBankId === null) {
          renderBankList();
          renderStudyStats();
          renderStudyMain();
        } else {
          location.hash = '#/study';
        }
        return;
      }
      if (parseRoute()[1] === id) {
        state.selectedBankId = id;
        if (!state.studySession || state.studySession.bankId !== id) startStudySession(id, 'due');
        state.studyBrowser = false;
        renderBankList();
        renderStudyStats();
        renderStudyMain();
      } else {
        location.hash = `#/study/${encodeURIComponent(id)}`;
      }
    });
  }

  function shuffle(items) {
    for (let i = items.length - 1; i > 0; i -= 1) {
      const j = Math.floor(Math.random() * (i + 1));
      [items[i], items[j]] = [items[j], items[i]];
    }
    return items;
  }

  function currentBank() {
    return state.banks.find((b) => b.id === state.selectedBankId) || null;
  }

  function studyRecord(bankId, cardIndex) {
    const bank = state.study[bankId];
    return bank ? bank[String(cardIndex)] || null : null;
  }

  function isWeakRecord(rec) {
    if (!rec) return false;
    if (rec.rating === 'again' || rec.rating === 'hard') return true;
    if (rec.ease < 2.2) return true;
    if (rec.lapses > 0 && rec.reps < 4) return true;
    return false;
  }

  function isDueRecord(rec, now) {
    if (!rec) return false;
    const due = new Date(rec.due).getTime();
    return Number.isFinite(due) && due <= now;
  }

  function cardStatus(bankId, cardIndex, now) {
    const rec = studyRecord(bankId, cardIndex);
    if (!rec) return 'new';
    if (isDueRecord(rec, now)) return isWeakRecord(rec) ? 'weak' : 'due';
    if (isWeakRecord(rec)) return 'weak-scheduled';
    return 'scheduled';
  }

  function sortableCardStatus(rec) {
    if (!rec) return 'new';
    if (isDueRecord(rec, Date.now())) return isWeakRecord(rec) ? 'weak' : 'due';
    return isWeakRecord(rec) ? 'weak' : 'scheduled';
  }

  function bankStats(bank) {
    const ratings = state.study[bank.id] || {};
    const now = Date.now();
    const todayEnd = startOfDay(new Date()).getTime() + DAY_MS;
    const stats = {
      total: bank.cards.length,
      seen: 0,
      newCount: 0,
      dueReview: 0,
      dueToday: 0,
      weak: 0,
      known: 0,
      mature: 0,
      again: 0,
      hard: 0,
      good: 0,
      easy: 0,
      easeSum: 0,
    };
    for (let i = 0; i < bank.cards.length; i += 1) {
      const rec = ratings[String(i)];
      if (!rec) {
        stats.newCount += 1;
        stats.dueToday += 1;
        continue;
      }
      stats.seen += 1;
      const ease = Number.isFinite(rec.ease) ? rec.ease : 2.5;
      stats.easeSum += ease;
      if (rec.rating === 'good' || rec.rating === 'easy') stats.known += 1;
      if (rec.rating === 'again') stats.again += 1;
      else if (rec.rating === 'hard') stats.hard += 1;
      else if (rec.rating === 'good') stats.good += 1;
      else if (rec.rating === 'easy') stats.easy += 1;
      if (rec.interval >= STUDY_INTERVALS.matureInterval) stats.mature += 1;
      if (isWeakRecord(rec)) stats.weak += 1;
      const due = new Date(rec.due).getTime();
      if (Number.isFinite(due)) {
        if (due <= now) stats.dueReview += 1;
        if (due < todayEnd) stats.dueToday += 1;
      }
    }
    stats.dueNow = stats.dueReview + stats.newCount;
    stats.modeCounts = {
      due: stats.dueReview + stats.newCount,
      all: stats.total,
      weak: stats.weak,
      new: stats.newCount,
    };
    stats.avgEase = stats.seen ? stats.easeSum / stats.seen : 2.5;
    return stats;
  }

  function globalStudyStats() {
    const now = Date.now();
    let totalCards = 0;
    let seen = 0;
    let known = 0;
    let dueToday = 0;
    let dueNow = 0;
    let weak = 0;
    let newCount = 0;
    const perBank = new Map();
    for (const bank of state.banks) {
      const stats = bankStats(bank);
      perBank.set(bank.id, stats);
      totalCards += stats.total;
      seen += stats.seen;
      known += stats.known;
      dueToday += stats.dueToday;
      dueNow += stats.dueNow;
      weak += stats.weak;
      newCount += stats.newCount;
    }
    const todayReviews = state.reviews.days[dayKey(new Date())] || 0;
    let streak = 0;
    let cursor = startOfDay(new Date());
    if (!state.reviews.days[dayKey(cursor)]) cursor = new Date(cursor.getTime() - DAY_MS);
    while (state.reviews.days[dayKey(cursor)] > 0) {
      streak += 1;
      cursor = new Date(cursor.getTime() - DAY_MS);
    }
    const log = state.reviews.log || [];
    const graded = log.filter((entry) => entry.rating === 'good' || entry.rating === 'easy').length;
    const accuracy = log.length ? Math.round((graded / log.length) * 100) : 0;
    return {
      totalCards,
      seen,
      known,
      dueToday,
      dueNow,
      weak,
      newCount,
      todayReviews,
      streak,
      accuracy,
      totalReviews: log.length,
      perBank,
    };
  }

  function previewSchedule(bankId, cardIndex, rating) {
    const prev = studyRecord(bankId, cardIndex);
    const next = scheduleCard(prev, rating);
    if (rating === 'again') return '10m';
    const days = next.interval;
    if (days < 1) return '<1d';
    if (days === 1) return '1d';
    if (days < 30) return `${days}d`;
    if (days < 365) return `${Math.round(days / 30)}mo`;
    return `${(days / 365).toFixed(1)}y`;
  }

  function scheduleCard(prev, rating) {
    const now = new Date();
    const base = prev && typeof prev === 'object' ? prev : {
      ease: 2.5,
      interval: 0,
      reps: 0,
      lapses: 0,
      rating: null,
      last: null,
      due: null,
    };
    let ease = Number.isFinite(base.ease) ? base.ease : 2.5;
    let interval = Number.isFinite(base.interval) ? base.interval : 0;
    let reps = Number.isFinite(base.reps) ? base.reps : 0;
    let lapses = Number.isFinite(base.lapses) ? base.lapses : 0;
    let dueMs;
    if (rating === 'again') {
      lapses += 1;
      ease = Math.max(1.3, ease - 0.2);
      interval = 0;
      reps = 0;
      dueMs = now.getTime() + STUDY_INTERVALS.againMs;
    } else if (rating === 'hard') {
      ease = Math.max(1.3, ease - 0.15);
      interval = interval > 0 ? Math.max(1, Math.round(interval * 1.2)) : STUDY_INTERVALS.hardFirst;
      reps += 1;
      dueMs = now.getTime() + interval * DAY_MS;
    } else if (rating === 'good') {
      reps += 1;
      if (reps <= 1) interval = STUDY_INTERVALS.goodFirst;
      else if (reps === 2) interval = STUDY_INTERVALS.goodSecond;
      else interval = Math.max(1, Math.round(Math.max(interval, 1) * ease));
      dueMs = now.getTime() + interval * DAY_MS;
    } else {
      ease = Math.min(3.0, ease + 0.15);
      if (reps === 0 || interval === 0) interval = STUDY_INTERVALS.easyFirst;
      else interval = Math.max(interval + 1, Math.round(interval * ease * 1.3));
      reps += 1;
      dueMs = now.getTime() + interval * DAY_MS;
    }
    return {
      rating,
      ease: Math.round(ease * 100) / 100,
      interval,
      reps,
      lapses,
      due: new Date(dueMs).toISOString(),
      last: now.toISOString(),
    };
  }

  function startStudySession(bankId, mode) {
    const bank = state.banks.find((b) => b.id === bankId);
    if (!bank) return;
    const chosenMode = STUDY_MODES.some((m) => m.id === mode) ? mode : 'due';
    const now = Date.now();
    const indices = [];
    for (let i = 0; i < bank.cards.length; i += 1) {
      const rec = studyRecord(bankId, i);
      let include = false;
      if (chosenMode === 'all') include = true;
      else if (chosenMode === 'new') include = !rec;
      else if (chosenMode === 'weak') include = !!rec && isWeakRecord(rec);
      else include = !rec || isDueRecord(rec, now);
      if (include) indices.push(i);
    }
    state.studyBrowser = false;
    state.studySession = {
      bankId,
      mode: chosenMode,
      queue: shuffle(indices),
      pos: 0,
      revealed: false,
      reviewed: 0,
      counts: { again: 0, hard: 0, good: 0, easy: 0 },
      startedAt: Date.now(),
    };
  }

  function renderBankList() {
    const el = document.getElementById('bank-list');
    if (!el) return;
    const overview = globalStudyStats();
    const overviewActive = state.selectedBankId === null ? 'active' : '';
    let html = `<button type="button" class="bank-item overview-item ${overviewActive}" data-bank="__overview" style="margin-bottom:8px">
      <span class="b-top"><span>Overview &amp; heatmap</span><span class="b-badge ${overview.dueToday ? 'due' : ''}">${overview.dueToday} due</span></span>
      <span class="b-desc">All ${state.banks.length} decks · ${overview.totalCards} cards · ${overview.known} known</span>
    </button>`;
    html += state.banks.map((bank) => {
      const stats = overview.perBank && overview.perBank.get ? (overview.perBank.get(bank.id) || bankStats(bank)) : bankStats(bank);
      const pct = stats.total ? Math.round((stats.known / stats.total) * 100) : 0;
      const active = bank.id === state.selectedBankId ? 'active' : '';
      const dueLabel = stats.dueNow ? `${stats.dueNow} due` : (stats.seen === stats.total ? 'done' : '0 due');
      return `<button type="button" class="bank-item ${active}" data-bank="${esc(bank.id)}" style="margin-bottom:6px">
        <span class="b-top"><span>${esc(bank.label)}</span><span class="b-count">${stats.seen}/${stats.total}</span></span>
        <span class="b-desc">${esc(bank.description)}</span>
        <span class="b-meta"><span class="b-badge ${stats.dueNow ? 'due' : 'ok'}">${dueLabel}</span><span class="b-badge weak ${stats.weak ? '' : 'hidden'}">${stats.weak} weak</span><span class="b-badge new">${stats.newCount} new</span></span>
        <span class="b-progress"><i style="width:${pct}%"></i></span>
      </button>`;
    }).join('');
    el.innerHTML = html;
  }

  function renderStudyStats() {
    const el = document.getElementById('study-stats');
    if (!el) return;
    const bank = currentBank();
    if (!bank) {
      const stats = globalStudyStats();
      el.innerHTML = `<div class="study-stats">
        <div class="study-stat"><div class="s-val">${stats.known}</div><div class="s-label">Known</div></div>
        <div class="study-stat"><div class="s-val" style="color:var(--clay-deep)">${stats.dueToday}</div><div class="s-label">Due today</div></div>
        <div class="study-stat"><div class="s-val" style="color:var(--ochre)">${stats.streak}d</div><div class="s-label">Streak</div></div>
      </div>`;
      return;
    }
    const stats = bankStats(bank);
    el.innerHTML = `<div class="study-stats">
      <div class="study-stat"><div class="s-val">${stats.seen}<small>/${stats.total}</small></div><div class="s-label">Seen</div></div>
      <div class="study-stat"><div class="s-val" style="color:var(--green)">${stats.known}</div><div class="s-label">Known</div></div>
      <div class="study-stat"><div class="s-val" style="color:var(--red)">${stats.again + stats.hard}</div><div class="s-label">Needs work</div></div>
    </div>
    <div class="study-stats study-stats-secondary">
      <div class="study-stat"><div class="s-val">${stats.dueNow}</div><div class="s-label">Due now</div></div>
      <div class="study-stat"><div class="s-val">${stats.avgEase.toFixed(2)}</div><div class="s-label">Avg ease</div></div>
      <div class="study-stat"><div class="s-val">${stats.mature}</div><div class="s-label">Mature</div></div>
    </div>`;
  }

  function renderHeatmapHtml() {
    const days = 84;
    const today = startOfDay(new Date());
    const start = new Date(today.getTime() - (days - 1) * DAY_MS);
    const cells = [];
    let total = 0;
    let activeDays = 0;
    for (let i = 0; i < days; i += 1) {
      const d = new Date(start.getTime() + i * DAY_MS);
      const key = dayKey(d);
      const count = Number(state.reviews.days[key] || 0);
      total += count;
      if (count > 0) activeDays += 1;
      let level = 0;
      if (count >= 20) level = 4;
      else if (count >= 10) level = 3;
      else if (count >= 5) level = 2;
      else if (count >= 1) level = 1;
      const isToday = key === dayKey(today);
      cells.push(`<span class="heat-cell heat-l${level}${isToday ? ' today' : ''}" title="${key}: ${count} review${count === 1 ? '' : 's'}" aria-label="${key}: ${count} reviews"></span>`);
    }
    return {
      html: `<div class="heatmap-wrap">
        <div class="heatmap" role="img" aria-label="Review activity over the last 12 weeks">${cells.join('')}</div>
        <div class="heatmap-footer">
          <span>${total} reviews in 12 weeks · ${activeDays} active day${activeDays === 1 ? '' : 's'}</span>
          <span class="heat-legend">Less <i class="heat-cell heat-l0"></i><i class="heat-cell heat-l1"></i><i class="heat-cell heat-l2"></i><i class="heat-cell heat-l3"></i><i class="heat-cell heat-l4"></i> More</span>
        </div>
      </div>`,
    };
  }

  function renderStudyOverview(main) {
    const stats = globalStudyStats();
    const heat = renderHeatmapHtml();
    const deckCards = state.banks.map((bank) => {
      const s = stats.perBank.get(bank.id) || bankStats(bank);
      const knownPct = s.total ? Math.round((s.known / s.total) * 100) : 0;
      return `<button type="button" class="deck-card" data-open-bank="${esc(bank.id)}">
        <span class="deck-card-top"><span class="deck-title">${esc(bank.label)}</span><span class="deck-count">${s.known}/${s.total} known</span></span>
        <span class="deck-desc">${esc(bank.description)}</span>
        <span class="deck-pills">
          <span class="deck-pill due">${s.dueNow} due</span>
          <span class="deck-pill new">${s.newCount} new</span>
          <span class="deck-pill weak">${s.weak} weak</span>
        </span>
        <span class="b-progress"><i style="width:${knownPct}%"></i></span>
      </button>`;
    }).join('');
    const nextDeck = state.banks
      .map((bank) => ({ bank, stats: stats.perBank.get(bank.id) || bankStats(bank) }))
      .filter((entry) => entry.stats.dueNow > 0)
      .sort((a, b) => b.stats.dueNow - a.stats.dueNow)[0];
    main.innerHTML = `
      <div class="study-dashboard">
        <div class="study-dash-head">
          <div>
            <div class="dash-kicker">Spaced repetition dashboard</div>
            <h1>Study overview</h1>
            <p class="dash-sub">${stats.dueToday} card${stats.dueToday === 1 ? '' : 's'} due today across ${state.banks.length} decks. Rate recall honestly — Again resets the card to a 10-minute learning step.</p>
          </div>
          <div class="dash-actions">
            ${nextDeck
              ? `<button type="button" class="btn btn-primary" data-open-bank="${esc(nextDeck.bank.id)}">Study ${esc(nextDeck.bank.label)} →</button>`
              : '<span class="badge green">All caught up ✓</span>'}
            <button type="button" class="btn" data-dash-random>Random due deck</button>
          </div>
        </div>
        <div class="dash-grid">
          <div class="dash-stat-card"><div class="dash-val">${stats.dueToday}</div><div class="dash-label">Due today</div><div class="dash-note">${stats.dueNow} ready now · ${stats.newCount} new</div></div>
          <div class="dash-stat-card"><div class="dash-val">${stats.todayReviews}</div><div class="dash-label">Reviews today</div><div class="dash-note">${stats.streak}-day streak · ${stats.accuracy}% Good/Easy</div></div>
          <div class="dash-stat-card"><div class="dash-val">${stats.known}<small>/${stats.totalCards}</small></div><div class="dash-label">Cards known</div><div class="dash-note">${stats.seen} seen · ${stats.weak} weak</div></div>
          <div class="dash-stat-card"><div class="dash-val">${stats.totalReviews}</div><div class="dash-label">Lifetime reviews</div><div class="dash-note">Saved in this browser</div></div>
        </div>
        <section class="dash-section">
          <div class="dash-section-head"><h2>Review activity</h2><span>Last 12 weeks</span></div>
          <div class="dash-card">${heat.html}</div>
        </section>
        <section class="dash-section">
          <div class="dash-section-head"><h2>Decks</h2><span>Click a deck to study due cards</span></div>
          <div class="deck-grid">${deckCards}</div>
        </section>
      </div>`;
    main.querySelectorAll('[data-open-bank]').forEach((btn) => {
      btn.addEventListener('click', () => {
        location.hash = `#/study/${encodeURIComponent(btn.dataset.openBank)}`;
      });
    });
    const randomBtn = main.querySelector('[data-dash-random]');
    if (randomBtn) {
      randomBtn.addEventListener('click', () => {
        const withDue = state.banks.filter((bank) => bankStats(bank).dueNow > 0);
        const pool = withDue.length ? withDue : state.banks;
        if (!pool.length) return;
        const pick = pool[Math.floor(Math.random() * pool.length)];
        location.hash = `#/study/${encodeURIComponent(pick.id)}`;
      });
    }
  }

  function renderStudyBrowser(main, bank) {
    main.innerHTML = `
      <div class="study-browser">
        <div class="browser-head">
          <div>
            <button type="button" class="btn btn-sm btn-ghost" data-browse-back>← Back to study</button>
            <h1>${esc(bank.label)} <span class="browser-count">${bank.cards.length} cards</span></h1>
            <p class="dash-sub">${esc(bank.description)}</p>
          </div>
          <div class="search-wrap browser-search-wrap">
            <input id="study-browser-search" class="input" type="search" placeholder="Filter cards by text…" aria-label="Filter cards" value="${esc(state.studyBrowserQuery)}" autocomplete="off" spellcheck="false">
            <button type="button" class="search-clear" id="study-browser-clear" title="Clear filter" aria-label="Clear card filter" ${state.studyBrowserQuery ? '' : 'hidden'}>×</button>
          </div>
        </div>
        <div id="study-browser-list"></div>
      </div>`;
    const input = document.getElementById('study-browser-search');
    const clear = document.getElementById('study-browser-clear');
    input.addEventListener('input', () => {
      state.studyBrowserQuery = input.value;
      if (clear) clear.hidden = !input.value;
      renderStudyBrowserList(bank);
    });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') {
        input.value = '';
        state.studyBrowserQuery = '';
        if (clear) clear.hidden = true;
        renderStudyBrowserList(bank);
      }
    });
    if (clear) clear.addEventListener('click', () => {
      input.value = '';
      state.studyBrowserQuery = '';
      clear.hidden = true;
      input.focus();
      renderStudyBrowserList(bank);
    });
    main.querySelector('[data-browse-back]').addEventListener('click', () => {
      state.studyBrowser = false;
      renderStudyMain();
    });
    renderStudyBrowserList(bank);
  }

  function renderStudyBrowserList(bank) {
    const host = document.getElementById('study-browser-list');
    if (!host) return;
    const q = state.studyBrowserQuery.trim().toLowerCase();
    const now = Date.now();
    let shown = 0;
    const html = [];
    for (let i = 0; i < bank.cards.length; i += 1) {
      const card = bank.cards[i];
      if (q) {
        const haystack = `${card.front} ${card.back} ${SOURCE_LABELS[card.source] || card.source}`.toLowerCase();
        if (!haystack.includes(q)) continue;
      }
      shown += 1;
      const rec = studyRecord(bank.id, i);
      const status = cardStatus(bank.id, i, now);
      let statusLabel = 'New';
      if (status === 'due') statusLabel = 'Due now';
      else if (status === 'weak') statusLabel = 'Weak · due';
      else if (status === 'weak-scheduled') statusLabel = 'Weak';
      else if (status === 'scheduled') statusLabel = 'Scheduled';
      const meta = rec
        ? `Ease ${Number(rec.ease).toFixed(2)} · interval ${rec.interval === 0 ? '10m' : `${rec.interval}d`} · reps ${rec.reps}${rec.lapses ? ` · lapses ${rec.lapses}` : ''} · due ${formatDueShort(rec.due)}`
        : 'Unseen card';
      html.push(`<details class="browser-card" data-browser-card="${i}">
        <summary>
          <span class="browser-num">${i + 1}</span>
          <span class="browser-front">${esc(String(card.front).replace(/[*_`#]/g, '').slice(0, 180))}</span>
          <span class="browser-status st-${esc(status)}">${esc(statusLabel)}</span>
        </summary>
        <div class="browser-body">
          <div class="browser-meta">${esc(meta)} · ${esc(SOURCE_LABELS[card.source] || card.source)}</div>
          <div class="browser-answer md-body">${mdBlock(card.back)}</div>
          <div class="browser-actions">
            <button type="button" class="btn btn-sm" data-browser-reset="${i}">Reset card progress</button>
          </div>
        </div>
      </details>`);
    }
    host.innerHTML = shown
      ? `<div class="browser-summary">${shown} of ${bank.cards.length} cards</div>${html.join('')}`
      : `<div class="empty-state"><strong>No matching cards</strong><span>Try a different filter.</span></div>`;
    enhanceMarkdown(host);
    host.querySelectorAll('[data-browser-reset]').forEach((btn) => {
      btn.addEventListener('click', (e) => {
        e.preventDefault();
        e.stopPropagation();
        const idx = btn.dataset.browserReset;
        if (state.study[bank.id]) delete state.study[bank.id][String(idx)];
        saveStore(LS.study, state.study);
        toast('Card reset to new', 'success');
        renderBankList();
        renderStudyStats();
        renderStudyBrowserList(bank);
      });
    });
  }

  function revealStudyCard() {
    const session = state.studySession;
    if (!session || session.revealed || session.pos >= session.queue.length) return;
    session.revealed = true;
    renderStudyMain();
  }

  function recordReview(bankId, cardIndex, rating) {
    const now = new Date();
    const prev = studyRecord(bankId, cardIndex);
    const next = scheduleCard(prev, rating);
    if (!state.study[bankId]) state.study[bankId] = {};
    state.study[bankId][String(cardIndex)] = next;
    saveStore(LS.study, state.study);
    const key = dayKey(now);
    state.reviews.days[key] = (state.reviews.days[key] || 0) + 1;
    state.reviews.log.push({ ts: now.toISOString(), bank: bankId, card: cardIndex, rating });
    if (state.reviews.log.length > 1200) state.reviews.log = state.reviews.log.slice(-1200);
    saveStore(LS.reviews, state.reviews);
    noteSittingAct('review');
    return next;
  }

  function rateStudyCard(rating) {
    const session = state.studySession;
    if (!session || !session.revealed || session.pos >= session.queue.length) return;
    const bank = state.banks.find((b) => b.id === session.bankId);
    if (!bank) return;
    const cardIndex = session.queue[session.pos];
    recordReview(bank.id, cardIndex, rating);
    session.reviewed += 1;
    session.counts[rating] = (session.counts[rating] || 0) + 1;
    if (rating === 'again') {
      const target = Math.min(session.queue.length, session.pos + 5);
      session.queue.splice(target, 0, cardIndex);
    }
    session.pos += 1;
    session.revealed = false;
    renderBankList();
    renderStudyStats();
    renderStudyMain();
    const studyMain = document.getElementById('study-main');
    if (studyMain) studyMain.scrollTop = 0;
    window.scrollTo(0, 0);
  }

  function renderStudyMain() {
    const main = document.getElementById('study-main');
    if (!main) return;
    const bank = currentBank();
    if (!bank) {
      state.studySession = null;
      renderStudyOverview(main);
      return;
    }
    if (state.studyBrowser) {
      renderStudyBrowser(main, bank);
      return;
    }
    const session = state.studySession;
    if (!session || session.bankId !== bank.id) {
      startStudySession(bank.id, 'due');
      renderStudyMain();
      return;
    }
    const stats = bankStats(bank);
    const mode = STUDY_MODES.find((m) => m.id === session.mode) || STUDY_MODES[0];
    const modeBar = `
      <div class="study-modebar">
        <div class="mode-tabs" role="tablist" aria-label="Study mode">
          ${STUDY_MODES.map((m) => `<button type="button" class="mode-tab ${session.mode === m.id ? 'active' : ''}" data-mode="${esc(m.id)}" title="${esc(m.hint)}" role="tab" aria-selected="${session.mode === m.id}">${esc(m.label)} <span>${stats.modeCounts[m.id]}</span></button>`).join('')}
          <button type="button" class="mode-tab browse-tab" data-browse-toggle title="Browse all cards and their schedule">Browse cards</button>
        </div>
      </div>`;

    if (session.pos >= session.queue.length) {
      const emptyAtStart = session.reviewed === 0;
      const headline = emptyAtStart
        ? (session.mode === 'due' ? 'Nothing due right now' : 'No cards in this queue')
        : 'Round complete';
      const body = emptyAtStart
        ? (session.mode === 'due'
          ? `Every card in <strong>${esc(bank.label)}</strong> is scheduled for later. Come back when cards are due, or switch to a cram/weak drill.`
          : `There are no <strong>${esc(mode.label.toLowerCase())}</strong> cards in <strong>${esc(bank.label)}</strong>. Try another mode.`)
        : `You reviewed ${session.reviewed} card${session.reviewed === 1 ? '' : 's'} in the <strong>${esc(bank.label)}</strong> deck (${esc(mode.label)}).`;
      main.innerHTML = `
        <div class="study-wrap">
          ${modeBar}
          <div class="study-card">
            <div class="study-done">
              <div class="done-rule" aria-hidden="true"></div>
              <h2>${esc(headline)}</h2>
              <p>${body}</p>
              <div class="done-stats">
                <span class="badge" style="color:var(--red)">Again ${session.counts.again}</span>
                <span class="badge amber">Hard ${session.counts.hard}</span>
                <span class="badge green">Good ${session.counts.good}</span>
                <span class="badge violet">Easy ${session.counts.easy}</span>
              </div>
              <div class="done-next">
                <span><strong>${stats.dueNow}</strong> cards now due in this deck</span>
                <span><strong>${stats.known}/${stats.total}</strong> known · avg ease ${stats.avgEase.toFixed(2)}</span>
              </div>
              <div class="study-actions" style="justify-content:center">
                <button type="button" class="btn btn-primary" id="btn-new-round">${emptyAtStart && session.mode === 'due' ? 'Cram all cards' : 'Repeat this mode'}</button>
                <button type="button" class="btn" data-mode="weak">Drill weak cards</button>
                <button type="button" class="btn" data-browse-toggle>Browse cards</button>
                <a class="btn" href="#/study">Dashboard</a>
              </div>
            </div>
          </div>
        </div>`;
      bindStudyMainControls(main, bank);
      return;
    }

    const card = bank.cards[session.queue[session.pos]];
    const rec = studyRecord(bank.id, session.queue[session.pos]);
    const seenCount = stats.seen;
    const pct = session.queue.length ? Math.min(100, Math.round((session.pos / session.queue.length) * 100)) : 0;
    const answerMode = rec ? '' : 'new';
    const cardMeta = rec
      ? `${isWeakRecord(rec) ? 'Weak card' : 'Review'} · ease ${Number(rec.ease).toFixed(2)} · due ${formatDueShort(rec.due)}`
      : 'New card · first exposure';
    const backHtml = session.revealed
      ? `<div class="card-divider">Answer</div>
         <div class="card-back md-body">${mdBlock(card.back)}</div>
         <div class="rate-row">
           <button type="button" class="rate-btn again" data-rate="again"><strong>Again</strong><span>1 · ${esc(previewSchedule(bank.id, session.queue[session.pos], 'again'))}</span></button>
           <button type="button" class="rate-btn hard" data-rate="hard"><strong>Hard</strong><span>2 · ${esc(previewSchedule(bank.id, session.queue[session.pos], 'hard'))}</span></button>
           <button type="button" class="rate-btn good" data-rate="good"><strong>Good</strong><span>3 · ${esc(previewSchedule(bank.id, session.queue[session.pos], 'good'))}</span></button>
           <button type="button" class="rate-btn easy" data-rate="easy"><strong>Easy</strong><span>4 · ${esc(previewSchedule(bank.id, session.queue[session.pos], 'easy'))}</span></button>
         </div>`
      : `<div class="study-actions">
           <button type="button" class="btn btn-primary" id="btn-reveal">Show answer <span class="kbd">Space</span></button>
         </div>`;
    main.innerHTML = `
      <div class="study-wrap">
        ${modeBar}
        <div class="study-topline">
          <span class="badge teal">${esc(bank.label)}</span>
          <span class="muted" style="font-size:11.5px">Card ${session.pos + 1} of ${session.queue.length} · ${seenCount}/${bank.cards.length} seen · ${session.reviewed} reviewed</span>
          <div class="study-progress"><i style="width:${pct}%"></i></div>
        </div>
        <div class="study-card ${answerMode}">
          <div class="card-tag"><span>${esc(SOURCE_LABELS[card.source] || card.source)} · recall</span><span class="card-meta-tag">${esc(cardMeta)}</span></div>
          <div class="card-front md-body">${mdBlock(card.front)}</div>
          ${backHtml}
        </div>
        <div class="study-shortcuts">
          <span><span class="kbd">Space</span> reveal</span>
          <span><span class="kbd">1</span> Again</span>
          <span><span class="kbd">2</span> Hard</span>
          <span><span class="kbd">3</span> Good</span>
          <span><span class="kbd">4</span> Easy</span>
          <span><span class="kbd">B</span> browse</span>
        </div>
      </div>`;
    bindStudyMainControls(main, bank);
    const revealBtn = document.getElementById('btn-reveal');
    if (revealBtn) revealBtn.addEventListener('click', revealStudyCard);
    main.querySelectorAll('[data-rate]').forEach((btn) => {
      btn.addEventListener('click', () => rateStudyCard(btn.dataset.rate));
    });
    enhanceMarkdown(main);
    if (session.revealed) main.scrollTop = 0;
  }

  function bindStudyMainControls(main, bank) {
    main.querySelectorAll('[data-mode]').forEach((btn) => {
      btn.addEventListener('click', () => {
        startStudySession(bank.id, btn.dataset.mode);
        renderBankList();
        renderStudyStats();
        renderStudyMain();
      });
    });
    main.querySelectorAll('[data-browse-toggle]').forEach((btn) => {
      btn.addEventListener('click', () => {
        state.studyBrowser = true;
        state.studyBrowserQuery = '';
        renderStudyMain();
      });
    });
    const newRound = document.getElementById('btn-new-round');
    if (newRound) {
      newRound.addEventListener('click', () => {
        const session = state.studySession;
        const nextMode = session && session.mode === 'due' && session.reviewed === 0 ? 'all' : (session ? session.mode : 'due');
        startStudySession(bank.id, nextMode);
        renderStudyMain();
      });
    }
  }

  function showStudy() {
    if (state.mounted !== 'study') buildStudyShell();
    const requested = state.selectedBankId;
    const bank = requested ? state.banks.find((b) => b.id === requested) : null;
    if (!bank) {
      state.selectedBankId = null;
      state.studySession = null;
      renderBankList();
      renderStudyStats();
      renderStudyMain();
      return;
    }
    state.selectedBankId = bank.id;
    if (!state.studySession || state.studySession.bankId !== bank.id) startStudySession(bank.id, 'due');
    renderBankList();
    renderStudyStats();
    renderStudyMain();
  }

  // ------------------------------------------------------------------- labs
  function buildLabsShell() {
    document.getElementById('view-root').innerHTML = `
      <div class="labs-layout">
        <aside class="sidebar" aria-label="Lab tracks and search">
          <div class="sidebar-head">
            <div class="sidebar-title-row">
              <span class="sidebar-title">Rust Labs</span>
              <span class="sidebar-sub" id="labs-count-label"></span>
            </div>
            <div class="search-wrap">
              <input id="lab-search" class="input" type="search" placeholder="Search labs, concepts, tags…" aria-label="Search labs" autocomplete="off" spellcheck="false">
              <button class="search-clear" id="lab-search-clear" type="button" title="Clear search" aria-label="Clear lab search" hidden>×</button>
            </div>
            <div class="faint" style="font-size:11.5px;margin-top:6px">Hands-on Rust projects for transformer internals, DeepSeek, the AI & networking crash courses, GPU kernels, Candle and Burn.</div>
          </div>
          <div class="sidebar-list">
            <div id="labs-track-list"></div>
          </div>
        </aside>
        <section class="labs-main" id="labs-main"></section>
      </div>`;
    state.mounted = 'labs';
    const input = document.getElementById('lab-search');
    const clear = document.getElementById('lab-search-clear');
    input.value = state.filters.labQuery;
    syncClearButton(input, clear);
    const refresh = () => {
      renderLabsTracks();
      renderLabsMain();
    };
    input.addEventListener('input', () => {
      state.filters.labQuery = input.value;
      syncClearButton(input, clear);
      refresh();
    });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') {
        input.value = '';
        state.filters.labQuery = '';
        syncClearButton(input, clear);
        refresh();
      }
    });
    clear.addEventListener('click', () => {
      input.value = '';
      state.filters.labQuery = '';
      syncClearButton(input, clear);
      input.focus();
      refresh();
    });
    document.getElementById('labs-track-list').addEventListener('click', (e) => {
      const btn = e.target.closest('[data-lab-track]');
      if (!btn) return;
      state.selectedLabTrack = btn.dataset.labTrack;
      const hash = state.selectedLabTrack === 'all' ? '#/labs' : `#/labs/${encodeURIComponent(state.selectedLabTrack)}`;
      history.replaceState(null, '', hash);
      refresh();
    });
  }

  function labsData() {
    const data = state.labs || { labs: [], tracks: [], crates: [] };
    return {
      labs: Array.isArray(data.labs) ? data.labs : [],
      tracks: Array.isArray(data.tracks) ? data.tracks : [],
      crates: Array.isArray(data.crates) ? data.crates : [],
    };
  }

  function filteredLabs() {
    const { labs } = labsData();
    const q = state.filters.labQuery.trim().toLowerCase();
    const track = state.selectedLabTrack || 'all';
    return labs.filter((lab) => {
      if (track !== 'all' && lab.track !== track) return false;
      if (!q) return true;
      return [
        lab.title,
        lab.summary,
        lab.challenge,
        lab.module,
        lab.crate,
        lab.difficulty,
        (lab.tags || []).join(' '),
        (lab.concepts || []).join(' '),
      ].some((field) => String(field || '').toLowerCase().includes(q));
    });
  }

  function renderLabsTracks() {
    const el = document.getElementById('labs-track-list');
    if (!el) return;
    const { labs, tracks } = labsData();
    const active = state.selectedLabTrack || 'all';
    const countAll = labs.length;
    let html = `<button type="button" class="ref-cat-item ${active === 'all' ? 'active' : ''}" data-lab-track="all">
      <span class="c-name">All labs</span><span class="c-n">${countAll}</span>
    </button>`;
    html += tracks.map((track) => {
      const count = labs.filter((lab) => lab.track === track.id).length;
      return `<button type="button" class="ref-cat-item track-item ${active === track.id ? 'active' : ''}" data-lab-track="${esc(track.id)}">
        <span class="c-name">${esc(track.title)}</span><span class="c-n">${count}</span>
      </button>`;
    }).join('');
    const tracksInfo = tracks.map((track) => {
      if (active !== track.id) return '';
      return `<div class="lab-track-note">${esc(track.description)}</div>`;
    }).join('');
    el.innerHTML = html + tracksInfo;
    const countLabel = document.getElementById('labs-count-label');
    if (countLabel) countLabel.textContent = `${filteredLabs().length} / ${countAll}`;
  }

  function difficultyClass(diff) {
    return `diff-${String(diff || 'foundation').toLowerCase()}`;
  }

  function renderLabsMain() {
    const main = document.getElementById('labs-main');
    if (!main) return;
    const { labs, tracks, crates } = labsData();
    const matches = filteredLabs();
    const activeTrack = state.selectedLabTrack || 'all';
    const track = tracks.find((t) => t.id === activeTrack);
    const totalMinutes = matches.reduce((n, lab) => n + (Number(lab.minutes) || 0), 0);
    const trackLabel = (id) => {
      const t = tracks.find((x) => x.id === id);
      return t ? t.title.replace(/^\d+\s*·\s*/, '') : id;
    };
    const cratesHtml = crates.map((crate) => `
      <div class="lab-crate-card">
        <div class="lab-crate-head">
          <span class="lab-crate-name">${esc(crate.name)}</span>
          <span class="lab-offline ${crate.offline ? 'yes' : 'no'}">${crate.offline ? 'offline ✓' : 'needs crates.io'}</span>
        </div>
        <p class="lab-crate-desc">${esc(crate.description)}</p>
        <div class="lab-crate-meta"><code>${esc(crate.path)}</code><span>${esc(crate.toolchain)}</span></div>
        <div class="lab-command">
          <code>${esc(crate.run)}</code>
          <button type="button" class="copy-code lab-copy" data-copy-command>Copy</button>
        </div>
      </div>`).join('');

    const cardsHtml = matches.map((lab) => {
      const concepts = (lab.concepts || []).map((c) => `<span class="tag">${esc(c)}</span>`).join('');
      const tags = (lab.tags || []).map((t) => `<span class="lab-hash">#${esc(t)}</span>`).join('');
      const hints = (lab.hints || []).map((h) => `<li>${esc(h)}</li>`).join('');
      const sourceUrl = `${REPO_BLOB_BASE}${String(lab.path || '').split('/').map(encodeURIComponent).join('/')}`;
      return `<article class="lab-card" data-lab-id="${esc(lab.id)}">
        <div class="lab-card-top">
          <span class="lab-diff ${difficultyClass(lab.difficulty)}">${esc(lab.difficulty)}</span>
          ${lab.level ? `<span class="lab-level">Stage ${esc(String(lab.level))}</span>` : ''}
          <span class="lab-track-pill">${esc(trackLabel(lab.track))}</span>
          <span class="lab-minutes">${esc(String(lab.minutes || 0))} min</span>
        </div>
        <h2 class="lab-title">${esc(lab.title)}</h2>
        <p class="lab-summary">${esc(lab.summary)}</p>
        <div class="lab-concepts">${concepts}</div>
        <details class="lab-details">
          <summary>Exercise, command &amp; hints <span>${esc(lab.module)}</span></summary>
          <div class="lab-details-body">
            <div class="lab-section">
              <h4>Challenge</h4>
              <p>${esc(lab.challenge)}</p>
            </div>
            <div class="lab-section">
              <h4>Run the tests</h4>
              <div class="lab-command">
                <code>${esc(lab.command)}</code>
                <button type="button" class="copy-code lab-copy" data-copy-command>Copy</button>
              </div>
            </div>
            ${hints ? `<div class="lab-section"><h4>Hints</h4><ul class="lab-hints">${hints}</ul></div>` : ''}
            <div class="lab-section lab-links">
              ${lab.primer ? `<a href="#/primers/${esc(lab.primer)}">Read the companion primer →</a>` : ''}
              <a href="${esc(sourceUrl)}" target="_blank" rel="noopener noreferrer">Read ${esc(lab.path)} on GitHub ↗</a>
              <span class="lab-hash-row">${tags}</span>
            </div>
          </div>
        </details>
      </article>`;
    }).join('');

    main.innerHTML = `
      <div class="labs-inner">
        <div class="labs-hero">
          <div class="labs-hero-copy">
            <div class="dash-kicker">Rust ML &amp; systems labs</div>
            <h1>Build the internals,<br><em>not just the API call.</em></h1>
            <p class="dash-sub">${labs.length} hands-on labs across ${tracks.length} tracks: ML/LLM internals, DeepSeek architectures, the 9-stage AI &amp; networking crash courses, GPU kernels, plus Candle and Burn projects. Pure <code>std</code> crates run offline; Candle and Burn fetch dependencies from crates.io.</p>
            <div class="labs-hero-meta">
              <span><strong>${matches.length}</strong> labs shown</span>
              <span><strong>${totalMinutes}</strong> min estimated</span>
              <span><strong>${crates.filter((c) => c.offline).length}</strong> offline crate</span>
              ${track ? `<span>Track: <strong>${esc(track.title)}</strong></span>` : ''}
            </div>
          </div>
        </div>

        <section class="labs-section">
          <div class="dash-section-head"><h2>Crates &amp; quick start</h2><span>Copy a command and run it from the repo root</span></div>
          <div class="lab-crate-grid">${cratesHtml}</div>
        </section>

        <section class="labs-section">
          <div class="dash-section-head"><h2>${activeTrack === 'all' ? 'All labs' : esc(trackLabel(activeTrack))}</h2><span>${esc(track ? track.description : 'Pick a track in the sidebar or search across every lab.')}</span></div>
          <div class="lab-grid">
            ${cardsHtml || `<div class="empty-state"><strong>No labs found</strong><span>Try a different search or track.</span></div>`}
          </div>
        </section>
      </div>`;

    main.querySelectorAll('[data-copy-command]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const holder = btn.closest('.lab-command');
        const code = holder ? holder.querySelector('code') : null;
        const text = code ? code.textContent : '';
        copyText(text, 'Command copied to clipboard');
        btn.textContent = 'Copied';
        setTimeout(() => { if (btn.isConnected) btn.textContent = 'Copy'; }, 1400);
      });
    });
  }

  function showLabs() {
    if (state.mounted !== 'labs') buildLabsShell();
    if (state.selectedLabTrack !== 'all' && !labsData().tracks.some((t) => t.id === state.selectedLabTrack)) {
      state.selectedLabTrack = 'all';
    }
    const input = document.getElementById('lab-search');
    if (input && input.value !== state.filters.labQuery) {
      input.value = state.filters.labQuery;
      const clear = document.getElementById('lab-search-clear');
      syncClearButton(input, clear);
    }
    renderLabsTracks();
    renderLabsMain();
  }

  // --------------------------------------------------------- learning paths
  function pathById(id) {
    return LEARNING_PATHS.find((p) => p.id === id) || null;
  }

  function resolvePathStep(step) {
    if (!step || !step.kind) return null;
    if (step.kind === 'primer') {
      const article = state.articlesById.get(step.id);
      if (!article) return null;
      const done = !!state.read[step.id];
      return {
        kind: 'primer',
        kicker: 'Primer',
        title: article.title,
        sub: `${ARTICLE_CATS[article.category] || article.category} · ${article.est_minutes} min read`,
        href: `#/primers/${encodeURIComponent(step.id)}`,
        done,
        fraction: done ? 1 : 0,
        action: done ? 'Review primer' : 'Read primer',
      };
    }
    if (step.kind === 'deck') {
      const bank = state.banks.find((b) => b.id === step.id);
      if (!bank) return null;
      const stats = bankStats(bank);
      const fraction = stats.total ? stats.seen / stats.total : 0;
      const done = stats.total > 0 && stats.seen >= stats.total;
      return {
        kind: 'deck',
        kicker: 'Study deck',
        title: bank.label,
        sub: `${stats.seen}/${stats.total} cards seen · ${stats.dueNow} due now`,
        href: `#/study/${encodeURIComponent(step.id)}`,
        done,
        fraction,
        action: done ? 'Review deck' : 'Study deck',
      };
    }
    if (step.kind === 'project') {
      const project = state.projectsByCode.get(step.id);
      if (!project) return null;
      const done = !!state.solved[step.id];
      return {
        kind: 'project',
        kicker: 'Project',
        title: `${project.code} · ${project.title}`,
        sub: `${tierInfo(project.tier).short} · ${project.stack || 'Rust'} · ${project.test_count} tests`,
        href: `#/projects/${encodeURIComponent(project.code)}`,
        done,
        fraction: done ? 1 : 0,
        action: done ? 'Revisit project' : 'Open project',
      };
    }
    return null;
  }

  function pathProgress(path) {
    const steps = path.steps.map(resolvePathStep).filter(Boolean);
    const completed = steps.reduce((sum, step) => sum + step.fraction, 0);
    const doneSteps = steps.filter((step) => step.done).length;
    const percent = steps.length ? Math.round((completed / steps.length) * 100) : 0;
    const nextIndex = steps.findIndex((step) => !step.done);
    return { steps, total: steps.length, doneSteps, percent, nextIndex };
  }

  function buildPathsShell() {
    document.getElementById('view-root').innerHTML = `
      <div class="paths-layout">
        <aside class="sidebar" aria-label="Learning paths">
          <div class="sidebar-head">
            <div class="sidebar-title-row">
              <span class="sidebar-title">Learning Paths</span>
              <span class="sidebar-sub">${LEARNING_PATHS.length} roadmaps</span>
            </div>
            <div class="faint" style="font-size:11.5px">Guided routes across primers, study decks and projects. Progress follows your read, study and solved state.</div>
          </div>
          <div class="sidebar-list" id="path-list"></div>
        </aside>
        <section class="paths-main" id="paths-main"></section>
      </div>`;
    state.mounted = 'paths';
    document.getElementById('path-list').addEventListener('click', (e) => {
      const btn = e.target.closest('[data-path-id]');
      if (!btn) return;
      const id = btn.dataset.pathId;
      if (state.selectedPathId === id) {
        renderPathsList();
        renderPathsMain();
      } else {
        location.hash = `#/paths/${encodeURIComponent(id)}`;
      }
    });
  }

  function renderPathsList() {
    const el = document.getElementById('path-list');
    if (!el) return;
    const activeId = (pathById(state.selectedPathId) || LEARNING_PATHS[0]).id;
    el.innerHTML = LEARNING_PATHS.map((path) => {
      const prog = pathProgress(path);
      return `<button type="button" class="path-item ${path.id === activeId ? 'active' : ''}" data-path-id="${esc(path.id)}">
        <span class="path-item-title">${esc(path.title)}</span>
        <span class="path-item-desc">${esc(path.tagline)}</span>
        <span class="path-item-progress"><i style="width:${prog.percent}%"></i></span>
        <span class="path-item-meta">${prog.doneSteps}/${prog.total} steps · ${prog.percent}%</span>
      </button>`;
    }).join('');
  }

  function renderPathsMain() {
    const main = document.getElementById('paths-main');
    if (!main) return;
    const path = pathById(state.selectedPathId) || LEARNING_PATHS[0];
    if (!path) {
      main.innerHTML = `<div class="empty-state"><strong>No learning paths available</strong></div>`;
      return;
    }
    const prog = pathProgress(path);
    const pathIndex = LEARNING_PATHS.findIndex((p) => p.id === path.id);
    const nextStep = prog.nextIndex >= 0 ? prog.steps[prog.nextIndex] : null;
    const stepsHtml = prog.steps.map((step, index) => {
      let status = 'todo';
      let statusLabel = 'To do';
      if (step.done) {
        status = 'done';
        statusLabel = 'Done';
      } else if (index === prog.nextIndex) {
        status = 'next';
        statusLabel = 'Up next';
      }
      const pct = Math.round(Math.max(0, Math.min(1, step.fraction)) * 100);
      return `<div class="path-step ${status}">
        <div class="path-step-rail" aria-hidden="true"><span class="path-step-dot">${step.done ? '✓' : index + 1}</span></div>
        <div class="path-step-card">
          <div class="path-step-top">
            <span class="path-step-kind">${esc(step.kicker)}</span>
            <span class="path-step-status ${status}">${statusLabel}</span>
          </div>
          <a class="path-step-title" href="${step.href}">${esc(step.title)}</a>
          <div class="path-step-sub">${esc(step.sub)}</div>
          ${step.kind === 'deck' && step.fraction > 0 && !step.done
            ? `<div class="path-step-progress"><i style="width:${pct}%"></i></div>`
            : ''}
          <div class="path-step-foot">
            <a class="btn btn-sm ${status === 'next' ? 'btn-primary' : 'btn-quiet'}" href="${step.href}">${esc(step.action)} →</a>
          </div>
        </div>
      </div>`;
    }).join('');

    main.innerHTML = `
      <div class="paths-inner">
        <div class="paths-head">
          <div class="paths-kicker">Learning path ${pathIndex + 1} of ${LEARNING_PATHS.length}</div>
          <h1>${esc(path.title)}</h1>
          <p class="paths-tagline">${esc(path.tagline)}</p>
          <p class="paths-desc">${esc(path.desc)}</p>
          <div class="paths-progress-row">
            <div class="paths-progress"><i style="width:${prog.percent}%"></i></div>
            <span class="paths-progress-label">${prog.doneSteps}/${prog.total} steps · ${prog.percent}%</span>
          </div>
          ${nextStep
            ? `<a class="btn btn-primary" href="${nextStep.href}">${prog.doneSteps ? 'Continue path' : 'Start path'} · ${esc(nextStep.title)} →</a>`
            : `<span class="badge green">✓ Path complete</span>`}
        </div>
        <div class="path-steps" aria-label="${esc(path.title)} roadmap">${stepsHtml}</div>
      </div>`;
  }

  function showPaths() {
    if (state.mounted !== 'paths') buildPathsShell();
    renderPathsList();
    renderPathsMain();
  }

  // ------------------------------------------------------------- references
  function refKey(entry) {
    return `${entry.url || ''}|${entry.title || ''}`;
  }

  function isRefSaved(entry) {
    return !!state.savedRefs[refKey(entry)];
  }

  function toggleRefSaved(entry) {
    const key = refKey(entry);
    let saved;
    if (state.savedRefs[key]) {
      delete state.savedRefs[key];
      saved = false;
    } else {
      state.savedRefs[key] = {
        title: entry.title || '',
        url: entry.url || '',
        savedAt: new Date().toISOString(),
      };
      saved = true;
    }
    saveStore(LS.refs, state.savedRefs);
    toast(saved ? 'Saved to your reference list' : 'Removed from saved references', saved ? 'success' : '');
    return saved;
  }

  function openReference(entry) {
    state.filters.refQuery = (entry && entry.title) || '';
    state.filters.refCategory = 'all';
    if (location.hash === '#/references') showReferences();
    else location.hash = '#/references';
  }

  function buildRefsShell() {
    document.getElementById('view-root').innerHTML = `
      <div class="refs-layout">
        <aside class="sidebar" aria-label="Reference categories and search">
          <div class="sidebar-head">
            <div class="sidebar-title-row">
              <span class="sidebar-title">Reference Library</span>
              <span class="sidebar-sub" id="ref-count-label"></span>
            </div>
            <div class="search-wrap">
              <input id="ref-search" class="input" type="search" placeholder="Search references…" aria-label="Search references" autocomplete="off" spellcheck="false">
              <button class="search-clear" id="ref-search-clear" type="button" title="Clear search" aria-label="Clear reference search" hidden>×</button>
            </div>
          </div>
          <div class="sidebar-list" id="ref-cats"></div>
        </aside>
        <section class="refs-main" id="refs-main"></section>
      </div>`;
    state.mounted = 'references';
    const input = document.getElementById('ref-search');
    const clear = document.getElementById('ref-search-clear');
    input.value = state.filters.refQuery;
    syncClearButton(input, clear);
    const refresh = () => { renderRefCats(); renderRefsMain(); };
    input.addEventListener('input', () => {
      state.filters.refQuery = input.value;
      syncClearButton(input, clear);
      refresh();
    });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') {
        input.value = '';
        state.filters.refQuery = '';
        syncClearButton(input, clear);
        refresh();
      }
    });
    clear.addEventListener('click', () => {
      input.value = '';
      state.filters.refQuery = '';
      syncClearButton(input, clear);
      input.focus();
      refresh();
    });
    document.getElementById('ref-cats').addEventListener('click', (e) => {
      const btn = e.target.closest('[data-cat]');
      if (!btn) return;
      state.filters.refCategory = btn.dataset.cat;
      refresh();
    });
    document.getElementById('refs-main').addEventListener('click', (e) => {
      const sortBtn = e.target.closest('[data-ref-sort]');
      if (sortBtn) {
        state.filters.refSort = sortBtn.dataset.refSort === 'az' ? 'az' : 'curated';
        renderRefsMain();
        return;
      }
      const saveBtn = e.target.closest('.ref-save');
      if (saveBtn) {
        e.preventDefault();
        const saved = toggleRefSaved({
          title: saveBtn.dataset.refTitle || '',
          url: saveBtn.dataset.refUrl || '',
        });
        saveBtn.classList.toggle('saved', saved);
        saveBtn.setAttribute('aria-pressed', String(saved));
        saveBtn.textContent = saved ? '★' : '☆';
        saveBtn.title = saved ? 'Remove from saved' : 'Save reference';
        saveBtn.setAttribute('aria-label', saved ? 'Remove from saved' : 'Save reference');
        renderRefCats();
        const main = document.getElementById('refs-main');
        if (state.filters.refCategory === SAVED_REF_CAT && !saved && main) {
          const scroll = main.scrollTop;
          renderRefsMain();
          main.scrollTop = scroll;
        }
        return;
      }
      const copyBtn = e.target.closest('.ref-copy');
      if (copyBtn) {
        e.preventDefault();
        copyText(copyBtn.dataset.refCopy || '', 'Reference link copied');
        const old = copyBtn.textContent;
        copyBtn.textContent = '✓';
        setTimeout(() => { if (copyBtn.isConnected) copyBtn.textContent = old; }, 1200);
      }
    });
  }

  function renderRefCats() {
    const el = document.getElementById('ref-cats');
    if (!el) return;
    const totalAll = state.references.reduce((n, c) => n + c.entries.length, 0);
    const savedCount = Object.keys(state.savedRefs).length;
    let html = `<button type="button" class="ref-cat-item ${state.filters.refCategory === 'all' ? 'active' : ''}" data-cat="all">
      <span class="c-name">All references</span><span class="c-n">${totalAll}</span>
    </button>`;
    html += `<button type="button" class="ref-cat-item saved-filter ${state.filters.refCategory === SAVED_REF_CAT ? 'active' : ''}" data-cat="${SAVED_REF_CAT}">
      <span class="c-name">★ Saved</span><span class="c-n">${savedCount}</span>
    </button>`;
    html += `<div class="ref-cat-sep" aria-hidden="true"></div>`;
    html += state.references.map((cat) => {
      const active = state.filters.refCategory === cat.title ? 'active' : '';
      return `<button type="button" class="ref-cat-item ${active}" data-cat="${esc(cat.title)}">
        <span class="c-name">${esc(cat.title)}</span><span class="c-n">${cat.entries.length}</span>
      </button>`;
    }).join('');
    el.innerHTML = html;
  }

  function renderRefsMain() {
    const main = document.getElementById('refs-main');
    if (!main) return;
    const q = state.filters.refQuery.trim().toLowerCase();
    const selected = state.filters.refCategory;
    const sort = state.filters.refSort;
    const totalAll = state.references.reduce((n, c) => n + c.entries.length, 0);
    const savedCount = Object.keys(state.savedRefs).length;
    const groups = [];
    for (const cat of state.references) {
      if (selected !== 'all' && selected !== SAVED_REF_CAT && cat.title !== selected) continue;
      let entries = cat.entries.filter((e) => {
        if (selected === SAVED_REF_CAT && !isRefSaved(e)) return false;
        if (!q) return true;
        return [e.title, e.url, e.description].some((field) => String(field).toLowerCase().includes(q));
      });
      if (sort === 'az') entries = entries.slice().sort((a, b) => String(a.title).localeCompare(String(b.title)));
      if (entries.length) groups.push({ title: cat.title, entries });
    }
    const total = groups.reduce((n, g) => n + g.entries.length, 0);
    const label = document.getElementById('ref-count-label');
    if (label) label.textContent = `${total} / ${totalAll}`;
    const groupsHtml = groups.map((g) => `
      <section class="ref-category">
        <h2>${esc(g.title)} <span class="count">${g.entries.length}</span></h2>
        <div class="ref-cards">
          ${g.entries.map((entry) => {
            const saved = isRefSaved(entry);
            const key = refKey(entry);
            return `<article class="ref-card">
              <a class="ref-card-link" href="${esc(resolveRefUrl(entry.url))}" target="_blank" rel="noopener noreferrer">
                <span class="rc-title">${esc(entry.title)}</span>
                ${entry.url && entry.url !== entry.title ? `<span class="rc-url">${esc(entry.url)}</span>` : ''}
                ${entry.description ? `<span class="rc-desc">${esc(entry.description)}</span>` : ''}
              </a>
              <div class="ref-card-actions">
                <button type="button" class="ref-save ${saved ? 'saved' : ''}" data-ref-save="${esc(key)}" data-ref-url="${esc(entry.url || '')}" data-ref-title="${esc(entry.title || '')}" aria-pressed="${saved}" title="${saved ? 'Remove from saved' : 'Save reference'}" aria-label="${saved ? 'Remove from saved' : 'Save reference'}">${saved ? '★' : '☆'}</button>
                <button type="button" class="ref-copy" data-ref-copy="${esc(resolveRefUrl(entry.url || ''))}" title="Copy link" aria-label="Copy reference link">⧉</button>
              </div>
            </article>`;
          }).join('')}
        </div>
      </section>`).join('');
    const emptyHtml = selected === SAVED_REF_CAT
      ? `<div class="empty-state"><strong>No saved references yet</strong><span>Click ☆ on any reference to keep it here for later.</span></div>`
      : `<div class="empty-state"><strong>No references found</strong><span>Try a different search or category.</span></div>`;
    const summary = selected === SAVED_REF_CAT
      ? `${total} saved ${total === 1 ? 'reference' : 'references'}`
      : `${total} ${total === 1 ? 'entry' : 'entries'} across ${groups.length} ${groups.length === 1 ? 'category' : 'categories'} · ${savedCount} saved`;
    main.innerHTML = `
      <div class="refs-inner">
        <div class="refs-head">
          <div class="refs-head-row">
            <div>
              <h1>Reference Library</h1>
              <p>${summary}</p>
            </div>
            <div class="refs-controls">
              <div class="refs-sort" role="group" aria-label="Sort references">
                <button type="button" class="refs-sort-btn ${sort === 'curated' ? 'active' : ''}" data-ref-sort="curated" aria-pressed="${sort === 'curated'}">Curated</button>
                <button type="button" class="refs-sort-btn ${sort === 'az' ? 'active' : ''}" data-ref-sort="az" aria-pressed="${sort === 'az'}">A–Z</button>
              </div>
            </div>
          </div>
        </div>
        ${groupsHtml || emptyHtml}
      </div>`;
  }

  function showReferences() {
    if (state.mounted !== 'references') buildRefsShell();
    const input = document.getElementById('ref-search');
    if (input && input.value !== state.filters.refQuery) {
      input.value = state.filters.refQuery;
      const clear = document.getElementById('ref-search-clear');
      if (clear) syncClearButton(input, clear);
    }
    renderRefCats();
    renderRefsMain();
  }

  // ------------------------------------------------------- command palette
  function isTypingTarget(target) {
    if (!target) return false;
    const tag = target.tagName ? target.tagName.toLowerCase() : '';
    return tag === 'input' || tag === 'textarea' || tag === 'select' || !!target.isContentEditable;
  }

  function isInteractiveTarget(target) {
    return !!(target && typeof target.closest === 'function' && target.closest(
      'button, a, summary, input, select, textarea, [contenteditable="true"], [role="button"], [role="tab"], [role="menuitemradio"], [role="radio"]'
    ));
  }

  function buildCmdkItems(query) {
    const q = String(query || '').trim().toLowerCase();
    const items = [];
    const add = (group, label, sub, icon, run) => items.push({ group, label, sub, icon, run });
    const labCount = state.labs && Array.isArray(state.labs.labs) ? state.labs.labs.length : (state.meta && state.meta.lab_count) || 0;
    const navItems = [
      ['Projects', '300-project catalogue', '▦', '#/projects'],
      ['Primers', `${state.articles.length} long-form primers & deep dives`, '▤', '#/primers'],
      ['Study dashboard', 'Spaced-repetition overview, heatmap and decks', '◈', '#/study'],
      ['Rust Labs', `${labCount} ML / AI / networking / GPU labs`, '⚗', '#/labs'],
      ['Learning paths', `${LEARNING_PATHS.length} guided roadmaps across primers, decks & projects`, '➜', '#/paths'],
      ['References', 'Curated Rust & systems links with bookmarks', '§', '#/references'],
    ];
    for (const [label, sub, icon, hash] of navItems) {
      if (!q || `${label} ${sub}`.toLowerCase().includes(q)) {
        add('Navigate', label, sub, icon, () => { location.hash = hash; });
      }
    }
    const actions = [
      ['Download offline bundle', 'Get the whole studio as a static zip', '↓', () => openOfflineModal()],
      ['Change atmosphere', `Currently ${themeInfo(state.prefs.theme).label} — cycle Night Foundry / Blueprint / Oxide Paper`, '◐', () => cycleTheme()],
      ['Open field ledger', `${sealList().length} seals · ${(state.ledger.sittings || []).length} sittings`, '◈', () => openLedgerModal()],
      ['Keyboard shortcuts', 'Open the shortcut sheet', '⌨', () => openHelp()],
      ['Random project', 'Pick an unsolved starter project', '⚄', () => {
        const pick = randomProjectPick();
        if (pick) location.hash = `#/projects/${encodeURIComponent(pick.code)}`;
      }],
      ['Random primer', 'Open a random primer or deep dive', '▤', () => {
        const pool = state.articles;
        if (!pool.length) return;
        const pick = pool[Math.floor(Math.random() * pool.length)];
        location.hash = `#/primers/${encodeURIComponent(pick.id)}`;
      }],
      ['Random reference', 'Search a random reference entry', '§', () => {
        const pool = [];
        for (const cat of state.references) for (const entry of cat.entries) pool.push(entry);
        if (!pool.length) return;
        openReference(pool[Math.floor(Math.random() * pool.length)]);
      }],
    ];
    for (const [label, sub, icon, run] of actions) {
      if (!q || `${label} ${sub}`.toLowerCase().includes(q)) add('Actions', label, sub, icon, run);
    }
    if (q) {
      const articles = state.articles.filter((a) =>
        [a.title, a.subtitle, a.category, (a.tags || []).join(' ')].some((f) => String(f || '').toLowerCase().includes(q))
      ).slice(0, 6);
      for (const a of articles) {
        add('Primers', a.title, `${ARTICLE_CATS[a.category] || a.category} · ${a.est_minutes} min`, '▤', () => {
          location.hash = `#/primers/${encodeURIComponent(a.id)}`;
        });
      }
      const projects = state.projects.filter((p) =>
        [p.code, p.id, p.title, p.summary, p.concepts, p.stack].some((f) => String(f || '').toLowerCase().includes(q))
      ).slice(0, 8);
      for (const p of projects) {
        add('Projects', `${p.code} · ${p.title}`, `${tierInfo(p.tier).short} · ${p.stack || 'Rust'}`, '▦', () => {
          location.hash = `#/projects/${encodeURIComponent(p.code)}`;
        });
      }
      const banks = state.banks.filter((b) =>
        [b.label, b.description, b.id].some((f) => String(f || '').toLowerCase().includes(q))
      ).slice(0, 5);
      for (const b of banks) {
        const stats = bankStats(b);
        add('Study decks', b.label, `${stats.total} cards · ${stats.dueNow} due`, '◈', () => {
          location.hash = `#/study/${encodeURIComponent(b.id)}`;
        });
      }
      const refMatches = [];
      for (const cat of state.references) {
        for (const entry of cat.entries) {
          if ([entry.title, entry.url, entry.description, cat.title].some((f) => String(f || '').toLowerCase().includes(q))) {
            refMatches.push({ cat: cat.title, entry });
          }
        }
      }
      for (const { cat, entry } of refMatches.slice(0, 5)) {
        add('References', entry.title, `${cat} · ${entry.url || 'reference'}`, '§', () => openReference(entry));
      }
      const { labs, tracks } = labsData();
      const matchedLabs = labs.filter((lab) =>
        [lab.title, lab.summary, lab.challenge, lab.module, (lab.tags || []).join(' '), (lab.concepts || []).join(' ')]
          .some((f) => String(f || '').toLowerCase().includes(q))
      ).slice(0, 5);
      for (const lab of matchedLabs) {
        add('Labs', lab.title, `${lab.difficulty} · ${lab.minutes} min · ${lab.crate}`, '⚗', () => {
          const track = tracks.some((t) => t.id === lab.track) ? lab.track : null;
          const target = track ? `#/labs/${encodeURIComponent(track)}` : '#/labs';
          if (location.hash === target) showLabs();
          else location.hash = target;
        });
      }
    } else if (state.lastProject && state.projectsByCode.has(state.lastProject)) {
      const p = state.projectsByCode.get(state.lastProject);
      add('Jump back in', `${p.code} · ${p.title}`, 'Last opened project', '↺', () => {
        location.hash = `#/projects/${encodeURIComponent(p.code)}`;
      });
    }
    return items;
  }

  function renderCmdkResults() {
    const host = document.getElementById('cmdk-results');
    if (!host) return;
    const items = state.cmdkItems;
    if (!items.length) {
      host.innerHTML = `<div class="cmdk-empty">No matches for “${esc(state.cmdkQuery)}”. Try a project code, concept, or deck name.</div>`;
      return;
    }
    if (state.cmdkIndex >= items.length) state.cmdkIndex = 0;
    if (state.cmdkIndex < 0) state.cmdkIndex = items.length - 1;
    let html = '';
    let lastGroup = null;
    items.forEach((item, index) => {
      if (item.group !== lastGroup) {
        lastGroup = item.group;
        html += `<div class="cmdk-group">${esc(item.group)}</div>`;
      }
      html += `<button type="button" class="cmdk-item ${index === state.cmdkIndex ? 'active' : ''}" data-cmdk-index="${index}" role="option" aria-selected="${index === state.cmdkIndex}">
        <span class="cmdk-item-icon" aria-hidden="true">${item.icon}</span>
        <span class="cmdk-item-text">
          <span class="cmdk-item-label">${esc(item.label)}</span>
          <span class="cmdk-item-sub">${esc(item.sub)}</span>
        </span>
        <span class="cmdk-item-enter">↵</span>
      </button>`;
    });
    host.innerHTML = html;
    const active = host.querySelector('.cmdk-item.active');
    if (active && active.scrollIntoView) active.scrollIntoView({ block: 'nearest' });
  }

  function refreshCmdk() {
    state.cmdkItems = buildCmdkItems(state.cmdkQuery);
    renderCmdkResults();
  }

  function openCommandPalette() {
    const backdrop = document.getElementById('cmdk-backdrop');
    const input = document.getElementById('cmdk-input');
    if (!backdrop || !input) return;
    captureModalOpener();
    closeHelp();
    closeOfflineModal();
    closeLedgerModal();
    closeSidebarDrawer();
    closeThemeMenu(false);
    state.cmdkOpen = true;
    state.cmdkQuery = '';
    state.cmdkIndex = 0;
    backdrop.hidden = false;
    document.body.classList.add('modal-open');
    input.value = '';
    refreshCmdk();
    setTimeout(() => input.focus(), 0);
  }

  function closeCommandPalette() {
    const backdrop = document.getElementById('cmdk-backdrop');
    if (!backdrop || backdrop.hidden) {
      state.cmdkOpen = false;
      return;
    }
    state.cmdkOpen = false;
    backdrop.hidden = true;
    if (!anyModalOpen()) {
      document.body.classList.remove('modal-open');
      restoreFocusAfterModal();
    }
  }

  function runCmdkIndex(index) {
    const item = state.cmdkItems[index];
    if (!item) return;
    closeCommandPalette();
    item.run();
  }

  function openHelp() {
    const backdrop = document.getElementById('help-backdrop');
    if (!backdrop) return;
    captureModalOpener();
    closeCommandPalette();
    closeOfflineModal();
    closeLedgerModal();
    closeSidebarDrawer();
    closeThemeMenu(false);
    state.helpOpen = true;
    backdrop.hidden = false;
    document.body.classList.add('modal-open');
    const closeBtn = document.getElementById('btn-help-close');
    if (closeBtn) closeBtn.focus();
  }

  function closeHelp() {
    const backdrop = document.getElementById('help-backdrop');
    if (!backdrop || backdrop.hidden) {
      state.helpOpen = false;
      return;
    }
    state.helpOpen = false;
    backdrop.hidden = true;
    if (!anyModalOpen()) {
      document.body.classList.remove('modal-open');
      restoreFocusAfterModal();
    }
  }

  function refreshOfflineModal() {
    const manifest = state.manifest;
    const countsEl = document.getElementById('offline-counts');
    const filenameEl = document.getElementById('offline-filename');
    const sizeEl = document.getElementById('offline-size');
    const metaEl = document.getElementById('offline-meta');
    const link = document.getElementById('offline-download-link');
    const stats = globalStudyStats();
    const refTotal = state.references.reduce((n, c) => n + c.entries.length, 0);
    const labCount = state.labs && Array.isArray(state.labs.labs) ? state.labs.labs.length : (state.meta && state.meta.lab_count) || 0;
    const fallbackCounts = {
      projects: state.projects.length,
      primers: state.articles.length,
      decks: state.banks.length,
      cards: stats.totalCards,
      references: refTotal,
      labs: labCount,
    };
    const counts = manifest && manifest.counts ? manifest.counts : fallbackCounts;
    if (countsEl) {
      countsEl.textContent = `${counts.projects} projects, ${counts.primers} primers, ${counts.decks} decks (${counts.cards} cards), ${counts.references} references and ${counts.labs} labs`;
    }
    if (state.offlineCopy) {
      if (link) link.hidden = true;
      if (filenameEl) filenameEl.textContent = 'offline bundle';
      if (sizeEl) sizeEl.textContent = '';
      if (metaEl) metaEl.textContent = 'You are viewing the offline copy — no download needed.';
      return;
    }
    if (link) link.hidden = false;
    if (filenameEl) filenameEl.textContent = (manifest && manifest.filename) || 'rust-practice-studio.zip';
    if (link) link.setAttribute('href', `download/${(manifest && manifest.filename) || 'rust-practice-studio.zip'}`);
    if (sizeEl) {
      sizeEl.textContent = manifest && manifest.size_mb
        ? `· ${manifest.size_mb} MB`
        : '';
    }
    if (metaEl) {
      let built = '';
      if (manifest && manifest.generated_at) {
        const d = new Date(manifest.generated_at);
        if (!Number.isNaN(d.getTime())) {
          built = `Built ${d.toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' })}`;
        }
      }
      metaEl.textContent = built ? `${built} · static bundle` : 'Static HTML + WASM bundle';
    }
  }

  function openOfflineModal() {
    const backdrop = document.getElementById('offline-backdrop');
    if (!backdrop) return;
    captureModalOpener();
    closeCommandPalette();
    closeHelp();
    closeLedgerModal();
    closeSidebarDrawer();
    closeThemeMenu(false);
    state.offlineOpen = true;
    refreshOfflineModal();
    backdrop.hidden = false;
    document.body.classList.add('modal-open');
    const link = document.getElementById('offline-download-link');
    if (link) link.focus();
  }

  function closeOfflineModal() {
    const backdrop = document.getElementById('offline-backdrop');
    if (!backdrop || backdrop.hidden) {
      state.offlineOpen = false;
      return;
    }
    state.offlineOpen = false;
    backdrop.hidden = true;
    if (!anyModalOpen()) {
      document.body.classList.remove('modal-open');
      restoreFocusAfterModal();
    }
  }

  function initOverlays() {
    const cmdkBackdrop = document.getElementById('cmdk-backdrop');
    const cmdkInput = document.getElementById('cmdk-input');
    const cmdkResults = document.getElementById('cmdk-results');
    const helpBackdrop = document.getElementById('help-backdrop');
    const offlineBackdrop = document.getElementById('offline-backdrop');
    const btnCmdk = document.getElementById('btn-cmdk');
    const btnHelp = document.getElementById('btn-help');
    const btnTheme = document.getElementById('btn-theme');
    const btnDownload = document.getElementById('btn-download');
    const btnLedgerClose = document.getElementById('btn-ledger-close');
    const btnLedgerDone = document.getElementById('btn-ledger-done');
    const ledgerBackdrop = document.getElementById('ledger-backdrop');
    const sdEnd = document.getElementById('sd-end');
    const btnResetLocal = document.getElementById('btn-reset-local');
    if (btnResetLocal) btnResetLocal.addEventListener('click', () => {
      if (!confirm('Clear all local drafts, progress, study schedule, bookmarks, ledger entries and preferences in this browser?')) return;
      try {
        Object.keys(localStorage).filter((key) => key.startsWith('rp_web_')).forEach((key) => localStorage.removeItem(key));
      } catch (_err) { /* storage unavailable */ }
      location.reload();
    });
    if (btnCmdk) btnCmdk.addEventListener('click', openCommandPalette);
    if (btnHelp) btnHelp.addEventListener('click', openHelp);
    if (btnTheme) btnTheme.addEventListener('click', (e) => { e.stopPropagation(); toggleThemeMenu(); });
    document.querySelectorAll('[data-theme-option]').forEach((el) => {
      el.addEventListener('click', () => setTheme(el.dataset.themeOption));
    });
    if (btnDownload) btnDownload.addEventListener('click', openOfflineModal);
    if (btnLedgerClose) btnLedgerClose.addEventListener('click', closeLedgerModal);
    if (btnLedgerDone) btnLedgerDone.addEventListener('click', closeLedgerModal);
    if (ledgerBackdrop) ledgerBackdrop.addEventListener('click', (e) => {
      if (e.target === ledgerBackdrop) closeLedgerModal();
    });
    if (sdEnd) sdEnd.addEventListener('click', () => finishSitting(false));
    const btnMenu = document.getElementById('btn-menu');
    const sidebarScrim = document.getElementById('sidebar-scrim');
    const skipLink = document.getElementById('skip-link');
    const viewRoot = document.getElementById('view-root');
    if (btnMenu) btnMenu.addEventListener('click', () => setSidebarDrawer(!state.sidebarDrawerOpen));
    if (sidebarScrim) sidebarScrim.addEventListener('click', () => setSidebarDrawer(false));
    if (skipLink && viewRoot) {
      skipLink.addEventListener('click', (e) => {
        e.preventDefault();
        closeSidebarDrawer();
        viewRoot.focus({ preventScroll: true });
        viewRoot.scrollIntoView({ block: 'start' });
      });
    }
    if (viewRoot) {
      viewRoot.addEventListener('click', (e) => {
        if (!state.sidebarDrawerOpen) return;
        if (!e.target.closest('.sidebar')) return;
        const control = e.target.closest('button, a');
        if (!control) return;
        if (control.matches('[data-tier], .search-clear, .tier-pill, .refs-sort-btn')) return;
        closeSidebarDrawer();
      }, true);
    }
    window.addEventListener('resize', () => {
      updateMobileTopbarHeight();
      if (window.innerWidth > 720 && state.sidebarDrawerOpen) setSidebarDrawer(false);
    });
    updateMobileTopbarHeight();
    const offlineClose = document.getElementById('btn-offline-close');
    const offlineDone = document.getElementById('btn-offline-done');
    const offlineCopy = document.getElementById('btn-offline-copy');
    if (offlineClose) offlineClose.addEventListener('click', closeOfflineModal);
    if (offlineDone) offlineDone.addEventListener('click', closeOfflineModal);
    if (offlineCopy) {
      offlineCopy.addEventListener('click', () => {
        copyText('unzip rust-practice-studio.zip\ncd rust-practice-studio\n./serve.sh', 'Offline commands copied');
      });
    }
    if (offlineBackdrop) offlineBackdrop.addEventListener('click', (e) => {
      if (e.target === offlineBackdrop) closeOfflineModal();
    });
    const helpClose = document.getElementById('btn-help-close');
    const helpDone = document.getElementById('btn-help-done');
    if (helpClose) helpClose.addEventListener('click', closeHelp);
    if (helpDone) helpDone.addEventListener('click', closeHelp);
    if (helpBackdrop) helpBackdrop.addEventListener('click', (e) => {
      if (e.target === helpBackdrop) closeHelp();
    });
    if (cmdkBackdrop) cmdkBackdrop.addEventListener('click', (e) => {
      if (e.target === cmdkBackdrop) closeCommandPalette();
    });
    if (cmdkInput) {
      cmdkInput.addEventListener('input', () => {
        state.cmdkQuery = cmdkInput.value;
        state.cmdkIndex = 0;
        refreshCmdk();
      });
      cmdkInput.addEventListener('keydown', (e) => {
        if (e.key === 'ArrowDown') {
          e.preventDefault();
          state.cmdkIndex = Math.min(state.cmdkItems.length - 1, state.cmdkIndex + 1);
          renderCmdkResults();
        } else if (e.key === 'ArrowUp') {
          e.preventDefault();
          state.cmdkIndex = Math.max(0, state.cmdkIndex - 1);
          renderCmdkResults();
        } else if (e.key === 'Enter') {
          e.preventDefault();
          runCmdkIndex(state.cmdkIndex);
        } else if (e.key === 'Escape') {
          e.preventDefault();
          closeCommandPalette();
        }
      });
    }
    if (cmdkResults) {
      cmdkResults.addEventListener('click', (e) => {
        const item = e.target.closest('[data-cmdk-index]');
        if (!item) return;
        runCmdkIndex(Number(item.dataset.cmdkIndex));
      });
      cmdkResults.addEventListener('mousemove', (e) => {
        const item = e.target.closest('[data-cmdk-index]');
        if (!item) return;
        const idx = Number(item.dataset.cmdkIndex);
        if (idx !== state.cmdkIndex) {
          state.cmdkIndex = idx;
          cmdkResults.querySelectorAll('.cmdk-item').forEach((el) => {
            const active = Number(el.dataset.cmdkIndex) === idx;
            el.classList.toggle('active', active);
            el.setAttribute('aria-selected', String(active));
          });
        }
      });
    }
  }

  // ------------------------------------------------------------- global hooks
  document.addEventListener('keydown', (e) => {
    if (e.key !== 'Tab') return;
    const dialog = document.querySelector('.modal-backdrop:not([hidden]) [role="dialog"]');
    if (!dialog) return;
    const focusables = Array.from(dialog.querySelectorAll('a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])'))
      .filter((el) => el.getClientRects().length > 0 && getComputedStyle(el).visibility !== 'hidden');
    if (!focusables.length) {
      e.preventDefault();
      return;
    }
    const first = focusables[0];
    const last = focusables[focusables.length - 1];
    if (e.shiftKey) {
      if (document.activeElement === first || !dialog.contains(document.activeElement)) {
        e.preventDefault();
        last.focus();
      }
    } else if (document.activeElement === last || !dialog.contains(document.activeElement)) {
      e.preventDefault();
      first.focus();
    }
  }, true);

  document.addEventListener('click', (e) => {
    if (!e.target.closest('.menu-wrap')) closeMoreMenu();
    if (!e.target.closest('.theme-wrap')) closeThemeMenu(false);
  });

  document.addEventListener('keydown', (e) => {
    if (state.themeMenuOpen && ['ArrowDown', 'ArrowRight', 'ArrowUp', 'ArrowLeft', 'Home', 'End'].includes(e.key)) {
      const options = Array.from(document.querySelectorAll('#theme-menu [data-theme-option]'));
      const idx = options.indexOf(document.activeElement);
      if (options.length) {
        e.preventDefault();
        let next = idx < 0 ? 0 : idx;
        if (e.key === 'ArrowDown' || e.key === 'ArrowRight') next = (next + 1) % options.length;
        else if (e.key === 'ArrowUp' || e.key === 'ArrowLeft') next = (next - 1 + options.length) % options.length;
        else if (e.key === 'Home') next = 0;
        else if (e.key === 'End') next = options.length - 1;
        options[next].focus();
      }
      return;
    }
    if ((e.metaKey || e.ctrlKey) && !e.altKey && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      if (state.cmdkOpen) closeCommandPalette();
      else openCommandPalette();
      return;
    }
    if (e.key === 'Escape') {
      if (state.themeMenuOpen) {
        closeThemeMenu(true);
        return;
      }
      if (state.cmdkOpen) {
        closeCommandPalette();
        return;
      }
      if (state.offlineOpen) {
        closeOfflineModal();
        return;
      }
      if (state.ledgerOpen) {
        closeLedgerModal();
        return;
      }
      if (state.helpOpen) {
        closeHelp();
        return;
      }
      if (state.sidebarDrawerOpen) {
        closeSidebarDrawer();
        return;
      }
      closeMoreMenu();
      if (state.briefOpen) setBriefOpen(false);
    }
    if (isTypingTarget(e.target) || isInteractiveTarget(e.target)) return;
    if (state.cmdkOpen || state.helpOpen || state.offlineOpen || state.ledgerOpen || state.themeMenuOpen || state.sidebarDrawerOpen) return;
    if (e.metaKey || e.ctrlKey || e.altKey) return;

    if (e.key === 'T') {
      e.preventDefault();
      cycleTheme();
      return;
    }
    if (e.key === '?') {
      e.preventDefault();
      openHelp();
      return;
    }
    // "g" prefix navigation: g p, g r, g s, g l, g f, g t, g d
    if (state.goPrefix === 'g') {
      if (e.key === 'd') {
        e.preventDefault();
        state.goPrefix = null;
        if (state.goTimer) { clearTimeout(state.goTimer); state.goTimer = null; }
        openOfflineModal();
        return;
      }
      const map = { p: '#/projects', r: '#/primers', s: '#/study', l: '#/labs', f: '#/references', t: '#/paths' };
      if (map[e.key]) {
        e.preventDefault();
        state.goPrefix = null;
        if (state.goTimer) { clearTimeout(state.goTimer); state.goTimer = null; }
        location.hash = map[e.key];
        return;
      }
    }
    if (e.key === 'g') {
      state.goPrefix = 'g';
      if (state.goTimer) clearTimeout(state.goTimer);
      state.goTimer = setTimeout(() => { state.goPrefix = null; state.goTimer = null; }, 900);
      return;
    }
    if (state.view === 'primers') {
      if (e.key === '[') { e.preventDefault(); setReaderScale(state.prefs.readerScale - 0.05); }
      else if (e.key === ']') { e.preventDefault(); setReaderScale(state.prefs.readerScale + 0.05); }
      else if (e.key === '0') { e.preventDefault(); setReaderScale(1); }
      else if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
        const article = activeArticle();
        if (!article) return;
        const idx = state.articles.findIndex((a) => a.id === article.id);
        const target = e.key === 'ArrowLeft' ? state.articles[idx - 1] : state.articles[idx + 1];
        if (target) {
          e.preventDefault();
          location.hash = `#/primers/${encodeURIComponent(target.id)}`;
        }
      }
    }
  });

  document.addEventListener('keydown', (e) => {
    if (state.view !== 'study') return;
    if (state.cmdkOpen || state.helpOpen || state.offlineOpen || state.ledgerOpen || state.themeMenuOpen || state.sidebarDrawerOpen) return;
    if (isTypingTarget(e.target) || isInteractiveTarget(e.target)) return;
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    const bank = currentBank();
    if (e.key.toLowerCase() === 'b' && bank) {
      e.preventDefault();
      state.studyBrowser = !state.studyBrowser;
      state.studyBrowserQuery = '';
      renderStudyMain();
      return;
    }
    if (state.studyBrowser) return;
    const session = state.studySession;
    if (!session) return;
    if (e.code === 'Space' || e.key === ' ') {
      if (session.pos < session.queue.length && !session.revealed) {
        e.preventDefault();
        revealStudyCard();
      } else if (session.revealed) {
        e.preventDefault();
      }
      return;
    }
    const map = { '1': 'again', '2': 'hard', '3': 'good', '4': 'easy' };
    if (map[e.key] && session.revealed) {
      e.preventDefault();
      rateStudyCard(map[e.key]);
    }
  });

  window.addEventListener('resize', () => {
    if (state.editor) {
      try { state.editor.refresh(); } catch (_err) { /* noop */ }
    }
  });

  window.addEventListener('beforeunload', flushDrafts);

  async function boot() {
    const manifestPromise = fetch('download/manifest.json', { cache: 'no-store' })
      .then((res) => (res.ok ? res.json() : null))
      .catch(() => null);
    try {
      await initWasm();
      const meta = wasmCall({ action: 'meta' });
      const projects = wasmCall({ action: 'projects' });
      const articles = wasmCall({ action: 'articles' });
      const cards = wasmCall({ action: 'cards' });
      const refs = wasmCall({ action: 'references' });
      let labs = null;
      try {
        labs = wasmCall({ action: 'labs' });
      } catch (err) {
        console.warn('labs unavailable', err);
      }
      state.manifest = await manifestPromise;
      state.offlineCopy = !!(state.manifest && state.manifest.offline_copy);

      state.meta = meta;
      state.projects = projects.projects || [];
      state.projects.forEach((p) => state.projectsByCode.set(p.code, p));
      backfillSeals();
      state.articles = articles.articles || [];
      state.articles.forEach((a) => state.articlesById.set(a.id, a));
      state.articleCategories = articles.categories || [];
      state.banks = cards.banks || [];
      state.references = refs.categories || [];
      state.labs = labs;
      applyPrefs();
      initOverlays();
      syncSittingDock();
      updateCounts();

      window.addEventListener('hashchange', handleRoute);
      if (!location.hash) {
        history.replaceState(null, '', '#/projects');
      }
      handleRoute();
    } catch (err) {
      const root = document.getElementById('view-root');
      if (root) {
        root.innerHTML = `<div class="boot-screen"><div>
          <div class="boot-title">Could not load the WASM core</div>
          <div class="boot-sub">${esc(err && err.message ? err.message : err)}<br>Make sure <code>rust_practice_web.wasm</code> is served next to <code>index.html</code>.</div>
        </div></div>`;
      }
      console.error('boot failed', err);
    }
  }

  boot();
})();
