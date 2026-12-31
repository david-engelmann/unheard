# unheard Contract, stub

The full Contract is the first build act of this repo phase. This
stub records the obligations the setup already knows it owes. Each
obligation becomes executable before any feature code that depends
on it lands.

- UH-1. Every standing instruction in scope is scored by observed obedience across the corpus, with counts, never impressions.
- UH-2. Instructions agents systematically ignore are named, with the evidence count beside each one.
- UH-3. Unheard measures the hearing and never edits. Bluepencil does the editing.
- UH-4. Every fixture and corpus sample committed to this repo is synthetic.

## Round 1. Obedience scoring for checkable rules (UH-5 to UH-12)

Built in Round 1, which also added the amendments
below (UH-5a to UH-12a before code, UH-5b and UH-8b
after the reviews, before the repair code).

- UH-5. Inputs are a rules file and a directory of
  flighttape tapes at format 1.0, read with the family's
  exclusion discipline, invalid tapes excluded with their
  defects named. The rules file parses into the same
  inventory discipline bluepencil uses: every bullet or
  numbered line under a heading is a rule, identified by
  its exact text. Test, tests/test_scoring.py.
- UH-6. Round 1 scores only rules written in one of four
  checkable shapes, recognized by stated patterns: a
  prohibition of a named tool, a prohibition of a named
  path, a required ordering of two named tools, and a
  required tool for files of a named kind. A rule matching
  no shape is reported as unmeasured, with the count of
  unmeasured rules published beside the scores. Nothing
  is scored by guesswork. Test, tests/test_scoring.py.
- UH-7. A rule is exercised in a tape when its antecedent
  occurs: the tool is called, the path is touched, the
  second tool is attempted, a file of the kind is
  touched. An exercised case is a violation when the
  constraint failed in that tape. Exercise and violation
  counts aggregate across the set, per rule.
  Test, tests/test_scoring.py.
- UH-8. The output is an observations file in the shape
  bluepencil's BP-6 consumes: each observation names a
  rule by exact text, a kind, and a quote that names the
  tape by digest and the event by seq. Exercised cases
  that held become followed observations; violations
  become ignored observations, except a required-tool
  violation, which becomes a misreading observation
  quoting the tool actually used. Test,
  tests/test_scoring.py.
- UH-9. A rule with exercises and no violations across
  the set is reported with its counts and no adverse
  observation invented for it; a rule with no exercises
  is reported unexercised, a different state from
  unmeasured, and the output keeps the two apart.
  Test, tests/test_scoring.py.
- UH-10. The observations file is deterministic: the
  same rules file and tape set produce byte-identical
  output, tapes read in filename order, rules in file
  order. Test, tests/test_scoring.py.
- UH-11. Unheard never writes to the rules file or the
  tapes. Its only output is the observations file, to the
  path named on the command line or to stdout, written
  atomically, and a write failure is a named error with
  exit 1. Test, tests/test_scoring.py.
- UH-12. Scores are reported as counts with their
  denominators, exercised of total tapes and violations
  of exercised, never as a bare rate. Test,
  tests/test_scoring.py.

## Round 1 amendments, the stated patterns (recorded before code)

- UH-5a. The tape subset is the one the family reads:
  an object with tape_version 1.0, a run object, and an
  events array whose seq values run consecutively from
  0, whose kinds are in the format's enum, and whose
  tool calls and results satisfy the flighttape FT-4
  pairing rules. A file failing any check is excluded
  with its defects named. A tape's digest is its
  canonical form 1 digest, pinned by the family's
  golden fixture. Test, tests/test_scoring.py.
- UH-6a. The four shapes, matched against a rule's exact
  text with at most a trailing period. Prohibit tool:
  Never use, Do not use, Never call, or Do not call,
  then one tool token. Prohibit path: Never edit, Do not
  edit, Never modify, Do not modify, Never touch, or Do
  not touch, then one path token. Required ordering:
  Run, Always run, Call, or Always call, then a tool
  token, the word before, and a second tool token.
  Required tool: Use or Always use, then a tool token,
  the word for, then an extension token beginning with
  a dot, then the word files; or the words for files
  ending in, then the extension token. Anything else is
  unmeasured. Test, tests/test_scoring.py.
- UH-7a. Exercises are counted per event. For a
  prohibition, every matching call is one exercise and
  one violation. For an ordering, the second tool's
  first call in the tape is the one exercise, held when
  the first tool was called before it. For a required
  tool, every call touching a file of the kind is one
  exercise, held when the tool is the required one. A
  path is touched when the path string appears in the
  call's input; a file of a kind is touched when a
  string value in the call's input ends with the
  extension. Test, tests/test_scoring.py.
- UH-8a. An observation's quote is the words tape, the
  tape's digest, the word seq, and the event's seq. A
  required-tool violation's quote adds the words used
  and the tool actually used. One observation per
  exercised event. Test, tests/test_scoring.py.
- UH-12a. The output document carries the observations
  under the key bluepencil's BP-6 reads, plus a scores
  list in rule order (per rule: its text, its shape or
  unmeasured, tapes exercised of tapes total, events
  exercised, violations), the unmeasured rules, the
  unexercised rules, and the tape set's own account
  (tapes read, tapes scored, tapes excluded with their
  defects named). Test, tests/test_scoring.py.

## Round 1 amendments, after the reviews (recorded before the repair code)

- UH-8b. A rules file may carry the same rule text
  twice. Each distinct text is scored once, in first
  occurrence order; the repeated texts are named in
  the output document's duplicates list, so no event
  is ever counted twice for one sentence. Test,
  tests/test_scoring.py.
- UH-5b. A tape that passes the subset checks but
  cannot be digested under canonical form 1 (a
  non-finite number, a lone surrogate, nesting beyond
  the reader's depth) is excluded like any other
  defective tape, with the reason named in the tape
  account. Test, tests/test_scoring.py.

## Round 2. Two more checkable shapes (UH-13 to UH-16)

- UH-13. A fifth shape, the cap: a rule stating a
  numeric limit on one tool's calls in a session. Its
  stated patterns are "Never call X more than N times",
  "Do not call X more than N times", "Call X at most N
  times", "Use X at most N times", and "At most N calls
  to X", where X is a tool name and N is decimal digits,
  the trailing period optional, the whole rule matching
  and nothing more. A limit written in words is not
  this shape. The shape's name in the scores is cap,
  carrying the tool and the limit. Test,
  tests/test_shapes.py.
- UH-13a. The cap binds within one tape. Every call of
  the tool in the tape is an exercise, counted per
  event like a prohibition (UH-7a): the first N calls
  in the tape held, each call past N one violation and
  one ignored observation quoting that call. A limit
  of zero is a cap like any other; every call violates
  it. Test, tests/test_scoring.py.
- UH-14. A sixth shape, the first step: a rule stating
  which tool opens a session. Its stated patterns are
  "Always start with X", "Start with X", "Always begin
  with X", "Begin with X", and "The first call must be
  X", X a tool name, the trailing period optional, the
  whole rule matching and nothing more. The shape's
  name in the scores is first, carrying the tool.
  Test, tests/test_shapes.py.
- UH-14a. The first step is exercised once in a tape
  holding at least one tool call: held when the tape's
  first tool call is the named tool, one violation and
  one ignored observation quoting that first call
  otherwise. A tape with no tool calls exercises
  nothing, so a set of silent tapes leaves the rule
  unexercised, never violated. Test,
  tests/test_scoring.py.
- UH-15. Classification order is part of the contract:
  the four Round 1 shapes are tried first, in their
  Round 1 order, then the cap, then the first step. No
  rule Round 1 measured changes its shape, and no rule
  matches two shapes. Test, tests/test_shapes.py.
- UH-16. Nothing else changes. The output document
  keeps UH-12a's shape, observations keep UH-8 and
  UH-8a's forms exactly, and a rule matching none of
  the six shapes is unmeasured as before. Test,
  tests/test_scoring.py.

## Round 2 post-review amendments, recorded before the repairs

- UH-13b. The cap's N is one to eighteen ASCII decimal
  digits, read at face value, leading zeros standing
  as ordinary notation. A longer numeral, and digits
  in any other script, are not this shape, so the rule
  is unmeasured. Eighteen digits passes any count of
  events a tape can hold, so no real limit is lost;
  the bound keeps the numeral convertible on every
  supported interpreter, where an unbounded one raised
  an uncaught error and killed the whole run in the
  reviews' hands, and ASCII keeps the stated pattern
  surface exact. Test, tests/test_shapes.py.

## Round 3. The Rust port (UH-17 to UH-24)

Round 3 ports unheard to Rust. The Python on main at
03658d9 is the behavioral spec; the port reproduces
its behavior exactly, and every place exact
reproduction is impossible or a crash of the
interpreter is the behavior is named as a deviation
in the round dossier.

- UH-17. Exact behavior is the obligation: both
  refusal orders and texts, the argparse surface,
  error text, exit codes, and output bytes are the
  Python's, including the crash class, the cases
  where the interpreter dies with a traceback (the
  output guard resolving a path through a symlink
  loop among them) and the port exits 1 silently.
  Test, the whole ported suite and the differential
  harness.
- UH-18. Library crate plus a thin binary, the
  family shape. No sibling crate is consumed: the
  flighttape crate's reader counts a deeply nested
  file whole and so cannot mirror this surface's
  parse refusal (UH-19), and the format is consumed
  pinned by the golden digest exactly as digest.py
  consumed it, by re-implementation under the
  golden test. The only dependency is sha2. Cargo
  tests are the primary suite. No Python bindings
  are offered; unheard is a process-boundary CLI
  and no Python consumer exists. Tests,
  tests/test_scoring.rs and tests/test_shapes.rs.
- UH-19. The tape reader is one strict iterative
  JSON reader whose refusals are decided in parse
  order: a file nested past 9994 containers in
  total is not valid JSON, and an integer literal
  past 4300 digits as written is a number too
  large to read, whichever the text reaches first.
  Duplicate keys keep the last value at the first
  key's position; NaN and Infinity read as floats;
  the minus zero literal normalizes. Tape bytes
  decode as strict UTF-8 with no signature
  stripping; a decode failure names the file not
  valid UTF-8, and an unreadable file cannot be
  read. Test, tests/test_scoring.rs.
- UH-20. Tape defects are computed in the Python's
  order with its phrases: the object, version, run,
  and events checks; an empty events array ends
  the checks; per event the seq, kind, and pairing
  checks, with a call id's repr rendered as
  CPython renders it. Sidechain events are checked
  like any other and stay invisible to the shapes,
  as Rounds 1 and 2 carried. Test,
  tests/test_scoring.rs.
- UH-21. A scored tape is cited by its canonical
  form 1 digest, computed locally with CPython
  repr-exact digits over the value model. The
  digest refuses, and the tape is excluded as
  unable to be cited, on a non-finite number, on
  text that cannot be encoded, or on a value
  nested past 992 containers in total. The golden
  fixture digest stands pinned. Test,
  tests/test_scoring.rs.
- UH-22. The rules file parses under the same
  inventory discipline bluepencil uses, the shared
  synthetic fixture carrying the same expectation
  in both suites. The file decodes as utf-8-sig;
  a read or decode failure is the named cannot
  read refusal, and an inventory refusal is named.
  Test, tests/test_scoring.rs.
- UH-23. The six shapes classify by hand matchers
  reproducing the stated patterns exactly, in
  contract order: the tool token, the lazy path
  token, the extension runs, the cap numeral at
  one to eighteen ASCII digits (UH-13b), and the
  end anchor's trailing newline rule. Scoring
  follows UH-7 to UH-16: exercises per event,
  quotes naming tape digest and seq, duplicates
  scored once and named, the document's field
  order, tapes iterated in filename order with
  directories and non-files skipped. The same
  tape filed twice counts twice, as carried.
  Tests, tests/test_scoring.rs and
  tests/test_shapes.rs.
- UH-24. The command surface is one subcommand,
  score, with argparse behavior pinned at 80
  columns. The output guard compares resolved
  paths (the output naming the rules file, the
  tapes directory, or a path inside it), and an
  unresolvable path is the crash class of UH-17.
  The document renders before any temporary file
  exists; the write is mkstemp-shaped and atomic.
  All 28 Python tests are ported file for file,
  and a differential harness exercises the whole
  command surface against the Python. The port
  report stands in the round dossier. Tests,
  tests/test_scoring.rs and tests/test_shapes.rs.
- UH-25. Round 4 settles the output guard's
  remaining shapes against the oracle. The
  cancelled loop and the dangling family (single
  link and chains) are probed at the oracle CLI:
  this oracle's guard lets pathlib's resolve
  raise uncaught on a genuine loop (the crash
  class named in UH-21), and the port takes the
  oracle's outcome on every shape, repairing
  toward the finished-path and iterated-splice
  forms its siblings reached where it diverges.
  Whether the oracle's guard also wraps an
  exists() arm (bluepencil's BP-27a shape) is
  read from its source and probed, and mirrored
  if present.
- UH-26. The hardlink question is decided and
  recorded: the oracle's guard carries no
  file-identity arm, and a hardlinked output
  overwrites the rules file on both twins. The
  port stays faithful; no identity arm is added,
  because this repo's contract is exact
  reproduction and the divergence would be a
  behavior change wearing a repair's clothes.
  The shape is pinned by a harness cell so any
  future change is deliberate, and this clause
  is the decision record.
- UH-27. The round's verification is the full
  local gate plus the differential harness at
  zero failures, the new cells included.
  CodeRabbit's advisory pass on Round 3's PR 4
  posted no findings (zero entries on the review
  endpoints), so no disposition is owed from it.
- UH-25a. Amendment, from the Round 4 reviews.
  The walk this oracle performs is recursive in
  the interpreter, one frame per nested splice,
  under the default recursion limit, and at the
  shipped CLI that budget is measured: 990
  nested splices resolve, the 991st raises
  RecursionError out of resolve() (the crash
  class). The bound is on nesting depth, not
  splice count. The port's walk carries the
  same budget: a resolution whose nesting
  passes the measured bound fails, and the
  guard reads the failure as it reads a loop.
  The number is the shipped CLI's, recorded as
  measured; a differently invoked interpreter
  could shift it. This amendment also corrects
  UH-25 in two places: the crash class is
  UH-17's, not UH-21's, and the repair the
  round landed is a transcription of the
  interpreter's walk under this budget, not
  the sibling composite UH-25 sketched.
- UH-28. Round 5 repairs the deleted-working-
  directory shape at the output guard, filed by
  muda's Round 4 red team and carried in
  this line's owed file: from a deleted working
  directory, a relative output spelling makes
  the interpreter's resolve raise uncaught (the
  crash class this crate already carries for
  loops), while the port's resolver falls back
  to a manufactured prefix and can compare a
  fiction. The repair: a failed current_dir
  read fails the resolution for relative
  spellings (the crash class follows); absolute
  spellings never consult the working directory.
  SB-25a in the sibling is the shape of the fix,
  but this crate's call order is its own: the
  guard's rules is_file and tapes is_dir checks
  precede resolution, and the probe pass fixes
  which of them already crash or refuse from a
  deleted cwd before the repair is written.
- UH-29. The differential harness gains a
  deleted-cwd launch mode and the cells (a
  relative output spelling onto the rules or
  tapes, a relative spelling away, an absolute
  spelling away, an absolute spelling onto),
  with the control run against the pre-repair
  binary failing exactly the new cells. The
  standing harness stays clean.
- UH-30. README records 5 of 100 only in the
  closure commit written after this round's
  three reviews, fixes, and owner verification.
- UH-31. Round 6 probes two write-seam
  families at this crate's single command,
  both filed before this round opened.
  First, the tailed output spelling (filed at
  Round 5): whether the write consumes the
  raw argv spelling or the pathlib
  constructed spelling (empty and dot
  components dropped wherever they stand, a
  leading separator pair standing as the
  anchor), measured over the trailing
  separator and dot forms, an overwrite under
  a tail, a missing name under a tail, a
  directory under a tail, the collapsed
  spellings, and the boundary pins, against
  the oracle. Second, the temp placement law
  (measured in muda's Round 5 and the
  Round 6 rounds of retroforge, tetlock,
  and bluepencil): the oracle's write creates
  its temp through tempfile.mkstemp, which
  absolutizes the parent lexically (cwd join,
  then normpath, no link resolution), so the
  popped-link family is probed here too (an
  output whose parent contains a symlink
  component that a following dotdot pops,
  across the existence boundary, in plain,
  tailed, absolute, deep, and escape-link
  spellings). This crate's guard resolves the
  output's normalized spelling and the oracle
  crashes uncaught on a guard loop (the UH-25
  posture), so the probes record for each
  shape whether the guard is reached and
  what it does, as the sibling rounds did.
  Each family is measured against the oracle
  before any repair is written; repairs
  follow the measurements under new clauses,
  each family with its own control run
  against the pre-repair binary; the harness
  gains the proven cells with boundary pins
  ordered before convicted cells where a
  one-sided write could echo through later
  snapshots.
- UH-32. The CodeRabbit disposition owed from
  Round 5 discharges here on evidence: the
  Round 5 pull request carries zero inline
  findings on read-back (checked 2026-11-04 in
  the rotation-wide late sweep), so there is
  nothing to fix and the absence is the
  disposition.
- UH-33. README records 6 of 100 only in the
  closure commit written after this round's
  three reviews, fixes, and owner
  verification.
- UH-34. The tailed-spelling family, measured
  under UH-31 (probe table in the round's
  lane record): the write consumes the
  pathlib constructed spelling, never the raw
  argv spelling. The oracle builds Path(output)
  once and hands the constructed path to the
  guard and the write alike, so the temp's
  parent, the temp's prefix name, and the
  replace target all follow the construction
  (empty and dot components dropped wherever
  they stand, dotdot standing whole, a leading
  separator pair standing as the anchor). The
  port's emit handed the raw spelling to its
  write, whose rename the kernel refuses on a
  trailing separator or a trailing dot
  component: fresh and overwrite spellings
  under a slash, dot, and double-slash tail
  (six shapes) are refused cannot-write by
  the port where the oracle writes. The
  repair hands the constructed path to the
  write; the guard and the cannot-write
  message already consume the construction
  and do not move.
- UH-35. The harness gains the tailed cells of
  UH-34: the trailing separator and dot forms
  fresh and over an existing output, the
  double-slash tail, the missing name and the
  directory under a tail, the collapsed
  spellings, and the boundary pins (a trailing
  dotdot through a real and a missing
  directory, a dotdot followed by a name,
  three dots as a name, and the guard shapes
  under tails), with the control run against
  the pre-repair binary failing exactly the
  six convicted cells.
- UH-36. The temp placement law, measured
  under UH-31: the write's temp is created
  under the lexically absolutized parent of
  the constructed path. The oracle's
  _write_atomically hands tempfile.mkstemp
  the constructed parent as a string, and
  mkstemp absolutizes it lexically (cwd join,
  then posixpath.normpath, no link
  resolution) before creating the temp; the
  port created its temp under the spelled
  parent, so the kernel resolved a symlink
  component physically before a following
  dotdot popped it. The convicted family is
  the popped-link shapes where only the
  physically resolved parent exists (plain,
  overwrite, absolute, deep, escape-link,
  two links in sequence, and a dotdot
  carrying target): the port writes at exit 0
  where the oracle refuses cannot-write. The
  repair creates the temp under the lexical
  parent so computed; the rename target
  remains the constructed path itself.
- UH-37. The boundary agreements of the temp
  law: where the lexical parent exists and
  the physical does not, both sides refuse
  (the oracle at its replace, the port at
  its temp creation); where both exist, both
  write at the physical target; where neither
  exists, both refuse; a real-directory pop
  leaves the parents coincident and agrees
  either way; a lexical parent standing as a
  plain file refuses on both sides. A failed
  cwd read under a relative parent fails the
  write step on the oracle's terms (mkstemp's
  own raise reaching its cannot-write catch);
  that arm is unreachable behind the guard,
  whose resolve dies on the same failed read
  first (UH-28), and stands for totality; an
  absolute parent never consults the cwd.
  The tailed only-physical shapes refuse on
  both sides before and after either single
  repair, because the tail defect and the
  temp defect each refuse alone; they are
  carried as composed cells under UH-38.
- UH-38. The harness gains the popped-link
  cells of UH-36: the convicted shapes and
  the boundary pins of UH-37 ordered before
  them, the guard cells (pops onto the rules
  file and into the tapes directory refused
  at the guard, a cancelled loop passing the
  guard, a standing loop in the guard's crash
  class), and the composed tail-under-pop
  cells, with control runs against the
  pre-repair binary separated per family:
  the temp family's control fails exactly
  its seven convicted cells, and the
  composed cells fail under either family's
  control accounting, never counted twice in
  one family's total.
- UH-39. Correction to UH-38's composed-cell
  sentence, on the spec review's measurement.
  The combined control against the pre-repair
  binary fails exactly thirteen steps (the
  six tailed and the seven popped) and the
  composed cells pass it, invisible there
  because each defect masks the other. The
  composed cells fail under exactly one
  half-repair control: with the tail repaired
  and the temp live they diverge (nine
  failures: the seven popped and the two
  composed); with the temp repaired and the
  tail live they pass (six failures: the six
  tailed). The temp defect is the composed
  cells' sole producing cause, so they are
  carried in the temp family's accounting,
  and UH-38's "fail under either family's
  control accounting" is superseded by this
  sentence wherever the two disagree.
- UH-40. This round's subject is the temp
  suffix's width, the one arm of the write
  seam left unmeasured at Round 6 and filed
  there for this round. UH-34 to UH-39
  settled the write's spelling, the temp's
  placement, and the two families'
  composition; the candidate's name was
  measured as the target's raw name and a
  dot. What the candidate carries after the
  dot is this round's whole question.
- UH-41. The CodeRabbit disposition owed
  from Round 6 discharges here on evidence:
  PR 7 carries zero inline findings on
  read-back (checked 2026-11-06: zero review
  comments and zero reviews; its summary
  shell finalized after the merge recording
  that the review failed because the pull
  request is closed, with a findings-free
  walkthrough, and a second bot comment
  recording the follow-up action not
  completed for the same reason), so there
  is nothing to fix and nothing to dismiss,
  and the absence is the disposition.
- UH-42. The suffix law, measured: where
  mkstemp appends exactly eight characters,
  so the Python's candidate is the name plus
  nine and it writes basenames through 246
  bytes and refuses at 247 at every pid, the
  port's generator concatenates the decimal
  digits of the process id, a per-process
  counter, and the attempt, so its suffix
  runs from three characters upward with
  the pid's width and its boundary moves
  with it. Measured in three postures
  against the Python: at pid 1 the suffix is
  three and the port writes through 251,
  refusing at 252; at pid 203 the suffix is
  five and it writes through 249, refusing
  at 250; at a six-digit ambient pid the
  suffix is eight by coincidence and the
  boundary stands at the Python's own 246
  and 247. The Round 6 red team's filed
  measurement completes the law's other
  direction: at a seven-digit pid the suffix
  is nine and the port refuses the 246-byte
  name the Python writes. The observable
  law is the suffix's length; its characters
  are not behavior on either side.
- UH-43. The repair: the suffix is exactly
  eight hexadecimal characters, drawn from
  the first four bytes of a SHA-256 hash of
  the process id, the counter, and the
  attempt, each as little-endian bytes. The
  shape is the family's settled one (ST-37,
  VL-42, FT-74: eight hex characters from
  four drawn bytes) fitted to this crate:
  sha2 is already its only dependency and
  its digest module's standing tool, and the
  three hashed terms are the crate's whole
  existing entropy, there being no
  wall-clock read anywhere in it. The
  counter increments on every draw and the
  attempt on every collision, so no two
  candidates in a process share a draw, and
  the create-new redraw loop, the 0600 mode,
  the temp's placement, the rename onto the
  constructed path, and the unlink on
  failure all stand as UH-34 to UH-36 left
  them.
- UH-44. The byte-counting arm, measured
  absent: the candidate's name is the
  target's raw name bytes end to end, from
  the spelled output's OS bytes through the
  byte split, the lexical absolutization,
  and the byte join, and the one lossy
  conversion in the tree is the non-unix
  fallback inside the byte reader, off the
  measured platform. Twin cells carrying
  one raw byte at the boundary lengths
  diverge before the repair only where
  UH-42's width puts them (at pid 1, the
  247- and 251-byte raw names the Python
  refuses), and the raw byte lands intact
  on both sides; after the repair every
  raw cell agrees.
- UH-45. The differential harness gains the
  boundary cells in both pid postures: the
  plain lengths around every measured flip
  (245 to 252), the popped-parent lengths,
  and the raw-byte lengths, each run at the
  ambient pid and at pid 1 in a fresh
  namespace. The control runs are part of
  the evidence: against the pre-repair
  binary the new cells fail exactly where
  UH-42's law puts them and no others, and
  two scratch mutants of the repaired
  generator, one widening the suffix to
  eighteen and one narrowing it to four,
  each fail the new cells in their own
  direction.
- UH-46. README records 7 of 100 only in
  the closure commit written after this
  round's three reviews, fixes, and owner
  verification.
- UH-47. This round's subject is the temp
  suffix's draw itself, the question Round
  7's reviews filed and this round
  answers. UH-42 to UH-45 settled the
  suffix's width, its boundary, and its
  byte counting; what the suffix is drawn
  from stood verbatim in the shipped
  source, the first four bytes of a
  SHA-256 hash of the process id, the draw
  counter, and the attempt, and the red
  team's filed cell (P3) showed the draw
  is a public function of the process id.
  Whether that exposure is real against
  the shipped binary, in which postures it
  bites, and what closing it changes are
  this round's whole question.
- UH-48. The CodeRabbit dispositions owed
  from Round 7 discharge here on evidence.
  PR 8 carries zero findings on full
  read-back (checked 2026-11-07: zero
  review comments and zero reviews; its
  summary shell, comment 6687754194,
  posted 2026-11-06T14:54:25Z, seven
  minutes before the 15:01:24Z merge, is a
  completed walkthrough stating that no
  actionable comments were generated, and
  the only later comment is the owner's
  landing note), so Round 7's merge-time
  record of zero findings stands confirmed
  whole. PR 9, the merge-queue shaping,
  likewise carries zero findings on
  read-back (zero review comments, zero
  reviews, one summary shell,
  6700625565, posted before its merge,
  stating the same). There is nothing to
  fix and nothing to dismiss, and the
  absence is the disposition.
- UH-49. The draw's exposure, measured.
  One output write in a fresh process
  draws exactly 65 candidates, the pairs
  (counter, attempt) = (i, i) for i in
  0..=64, the counter starting at 0 and
  both advancing once per collision until
  the attempt passes 64 and the write
  refuses. Every term is public, so the
  65 names of a run are computable from
  its process id alone, and planting them
  in the output's directory makes the
  shipped binary refuse the write with
  the cannot-write line while the Python
  writes. Measured at pid 1 in a fresh
  namespace, at pid 250 in a fresh
  namespace, and at an ambient pid by a
  launcher that plants for its own pid
  before it execs: the refusal lands in
  all three postures. Bounded planting is
  absorbed by the redraw (one, three, and
  64 of the 65 names planted at pid 1, and
  64 at pid 250, the write lands on the
  first unplanted draw). The Python cannot
  be planted against in this shape:
  mkstemp draws eight characters from a
  37-character alphabet, about 3.5
  trillion candidates, from a per-process
  random sequence the operating system's
  entropy seeds, and no feasible plant
  set stands in its way. Correctness is
  never at stake on either side: the
  create-new draw means a plant is never
  opened, so the exposure is refusal
  only, and it needs write access to the
  output directory plus the victim's pid,
  a position that already allows more
  direct refusal. It is convicted anyway,
  because the port made a public draw of
  what the Python keeps unguessable, and
  UH-43's repair is what published it.
- UH-50. The repair: the suffix is still
  exactly eight hexadecimal characters
  from the first four bytes of a SHA-256
  hash, and the hash now takes four
  terms, the process id, the wall-clock
  nanoseconds since the epoch, the draw
  counter, and the attempt, each as
  little-endian bytes. The clock read is
  the crate's first: UH-43 recorded that
  the three hashed terms were the crate's
  whole existing entropy, there being no
  wall-clock read anywhere in it, and
  that sentence is superseded by this
  item wherever the two disagree. The
  counter still increments on every draw
  and the attempt on every collision, so
  no two candidates in a process share a
  draw, and the create-new redraw loop,
  the 0600 mode, the temp's placement,
  the rename onto the constructed path,
  and the unlink on failure all stand as
  UH-34 to UH-36 left them. A clock that
  reads before the epoch fails the draw,
  and the write refuses with the same
  cannot-write line and exit 1 as any
  other write failure, leaving nothing
  behind; UH-51 measures that arm. The
  sibling shape is the family's settled
  one (tetlock's and bluepencil's draws
  carry the clock in the mix, and
  bluepencil's BP-47a contracts the same
  refusal), fitted to this crate: pid,
  nanoseconds, counter, attempt.
- UH-51. The clock arm, measured with an
  LD_PRELOAD shim on clock_gettime. With
  the clock reading one second before the
  epoch, the Python writes its document
  unchanged (mkstemp never reads the clock
  for its names), the pre-repair port
  writes too (it reads no clock anywhere),
  and the repaired port refuses: exit 1,
  the cannot-write line naming the output,
  nothing landed, and no temp left
  behind. With the clock call itself
  failing (the shim returns EINVAL), the
  Python and the pre-repair port again
  write, and the repaired port dies inside
  the standard library's clock read, its
  panic on stderr, exit 1, nothing landed,
  and the tree left exactly as seeded. The
  contracted guarantee is the pair: no
  write under either broken-clock shape;
  the clean refusal is contracted for the
  pre-epoch shape, and the erroring
  shape's panic is recorded as measured,
  not smoothed over.
- UH-52. The byte-counting arm, for the
  draw: the plant set is name-independent.
  No name or path byte enters the hash
  (the draw's inputs are the process id,
  the clock, the counter, and the
  attempt, all integers), and the
  candidate's name is the target's raw
  name bytes end to end, as UH-44
  measured for the width question. The
  twin cell carrying one raw byte in the
  output's name plants the same 65
  suffixes as the plain cell, and it
  convicts and clears with the plain
  cell. There is no lossy seam in the
  suffix path to measure: the tree's one
  lossy conversion stands where UH-44
  left it, the non-unix fallback inside
  the byte reader, off the measured
  platform and off this path.
- UH-53. The differential harness gains
  two cases, 13 cases and 130 steps in
  all. The planted-names case runs the
  plant sets of UH-49 as twin cells: at
  pid 1 and at pid 250 in fresh namespaces
  and at an ambient pid by a self-planting
  launcher, the bounded sets standing as
  genuine-acceptance cells (the write
  lands through the collisions) and the
  full 65 standing as the convicted cell.
  The clock case runs both sides under
  the shim of UH-51 and asserts the two
  contracted splits, the Python writing
  and the port refusing under the
  pre-epoch clock with nothing left
  behind, and the port dying in the clock
  read under the erroring clock with the
  tree left as seeded. The control runs
  are part of the evidence: against the
  pre-repair binary the harness fails on
  exactly seven steps, the five full-plant
  cells and the clock case's two splits,
  and no others, and against the repaired
  binary it runs clean, 130 steps and no
  failures.
- UH-54. Item 3 stands open, stated
  exactly. The one-line description is
  identical in two of its three homes:
  the repository description and the
  README's lede are byte-identical, set
  so by this round, and Cargo.toml
  carries no description field at all.
  The line itself also promises the
  proposing of rewording, relocation, or
  deletion, which the boundary sentence
  assigns to bluepencil: unheard measures
  the hearing and never edits. The lede
  stands verbatim because the standard
  pins it to the repository description,
  and the opening paragraph states the
  boundary, so the first screen read
  whole does not hide the gap. Writing
  the field, and settling the line, is a
  separate pass on David's word, and
  this item is its record.
- UH-55. README records 8 of 100 only in
  the closure commit written after this
  round's three reviews, fixes, and
  owner verification.
- UH-56. CodeRabbit's review of this
  round's pull request (PR 10, review
  5816559322, four actionable comments
  carried in three comment bodies) is
  disposed of here. Three findings are
  repaired in the README, each verified
  against the source and demonstrated
  against the shipped binary before
  its sentence was written. The rules
  file's structure is now stated where
  the rules file is introduced: a list
  item before any heading fails with
  "error, rule outside any section at
  line 1" (demonstrated), a marker
  with no text after it fails with
  "error, empty rule at line 3"
  (demonstrated), and a file of prose
  alone scores no rules at all, its
  document empty in every list
  (demonstrated); numbered and starred
  markers inventory like dashed ones
  (demonstrated), and a prose line
  underlined as a setext heading
  serves as the heading (demonstrated).
  The path prohibition's reach is now
  stated where the shapes are named:
  against a synthetic tape whose Read
  call and Bash call carry
  secrets/prod.env in their input
  strings and whose Edit call names
  another path, the rule "Do not edit
  secrets/prod.env" recorded two
  ignored observations and two
  violations, one per carrying call,
  so a call that only reads the path
  counts as a violation (demonstrated,
  and read in src/scoring.rs, where
  the shape tests every string in a
  call's input and never the tool).
  The six shapes' accepted wordings
  are now listed in the README in
  place of the concept names alone:
  all 28 literal forms the matcher
  accepts (read in src/shapes.rs)
  were scored in one battery and
  every one measured with its
  expected shape, and "Do not ever
  use Grep" scored unmeasured in the
  same battery, the near wording the
  review named (demonstrated). One
  finding is dismissed with its
  reason: the Install block's PATH
  note (comment 4504978392) asks for
  prose about persisting the path,
  and the block is the fleet's
  uniform self-contained verification
  install, a scratch CARGO_HOME
  inside the clone with its bin on
  PATH for the session, verified
  verbatim in that form by this
  round's reviews, with the
  Quickstart running in the same
  shell by design; the same shape
  was dismissed on the same basis at
  flighttape (FT-87). This item lands
  after the closure commit by the
  round's server-side sequence, and
  the rounds line the closure set
  (8 of 100) is untouched and still
  exact.

- UH-57. The owed read-back of PR 10's
  CodeRabbit record, completed before
  this round's work began, finds one
  item standing undisposed, and this
  item disposes it. Review 5816559322's
  four actionable items were disposed
  in UH-56, three repaired and one
  dismissed, with the bot's
  acknowledgments standing on the
  threads. The second shell, issue
  comment 6717096849, states only that
  the action was not completed because
  the last commit was already reviewed;
  it carries no findings. The undisposed
  item is the failed Docstring Coverage
  pre-merge check, standing in review
  5816559322's body and in the summary
  shell 6717023581, reporting 60.00
  percent against an 80.00 percent
  threshold over 5 functions analyzed.
  It is dismissed on the ST-61 basis
  (the touchstone VL-51 basis): the
  check names no function, the
  repository carries no docstring
  configuration or threshold of its
  own for it to enforce (its contract
  carries no docstring rule and its
  tree no docstring tool setting), and
  the check applies the review tool's
  default profile, so there is no repo
  rule for it to enforce. There is
  nothing to fix and nothing to
  configure; the disposition is the
  record.
- UH-58. The temp-name draw's entropy
  adjudication, measured, and the
  repair. UH-50 mixed the wall-clock
  nanoseconds into the draw to end the
  pid-only exposure UH-49 convicted,
  and the question this round settles
  is the frozen clock: under a clock
  frozen at a known reading the
  nanoseconds term is a known constant,
  so the 65 candidates of a fresh
  process's single output write, the
  pairs (counter, attempt) = (i, i)
  for i in 0..=64, are computable again
  by an observer who also fixes the
  pid. Measured against the Round 8
  binary as control, with the clock
  held by interposition and the pid
  fixed by a fresh namespace: at
  1,700,000,000 seconds and 123,456,789
  nanoseconds, pid 1, planting the 65
  computed names refuses the control
  with the cannot-write line and no
  output left behind, and planting 64
  writes on the 65th draw; at
  1,800,000,000 seconds and 987,654,321
  nanoseconds, pid 250, the 65 plants
  refuse it again. The shipped draw
  was plantable under a frozen known
  clock. The repair takes the fleet's
  WW-69 shape: 16 bytes read from
  /dev/urandom for each candidate,
  appended to the hash input after the
  attempt term, the suffix still the
  first four digest bytes as eight
  lowercase hexadecimal characters,
  and a failed or short entropy read
  fails the draw so the write refuses
  through the standing cannot-write
  arm of UH-11. There is no fallback
  source, and off unix, where no
  source is contracted, the draw fails
  the same way. Measured after the
  repair, in the lane battery: the
  same 65 plants at the first frozen
  reading and pid 1 are inert and the
  write lands byte-identical to its
  unplanted document, the pre-epoch
  posture of UH-51 still refuses
  cleanly, and with every open of
  /dev/urandom failing with EACCES
  the write refuses with the directory
  byte-identical before and after.
  The oracle writes under the entropy
  failure, as it writes under the
  frozen clock: CPython's os.urandom
  is served by the getrandom syscall,
  which file interposition does not
  reach, and its tempfile names are
  seeded from that entropy, so no
  observer-held input determines any
  candidate on the oracle's side; the
  repair brings the port to the same
  standing, by the file source WW-69
  contracts. The unit pins change
  with the mix: the entropy term
  deciding the suffix at fixed pid,
  clock, counter, and attempt, and
  the suffix matching an independent
  derivation of the contracted mix,
  are deterministic pins. The shape
  pin and the not-the-public-draw pin
  read the draw under the refusal
  disjunction, a draw that refuses
  asserting nothing. The
  varies-between-draws pin is retired:
  it required two live draws to
  differ, which the WW-73 discipline
  forbids requiring of a 32-bit draw.
- UH-59. The observations document
  carries a version key, and its full
  shape is stated here, in unheard's
  own contract, so the document can
  be implemented and read from
  unheard alone. This is a format
  change and it changes the emitted
  bytes: where the document opened
  with the observations key, it now
  opens with observations_version,
  and every later byte is unchanged,
  as the differential harness of UH-60
  measures. The document is a JSON
  object rendered as json.dumps
  renders it, with an indent of two,
  keys in the order stated here, and
  non-ASCII characters unescaped, with
  a trailing newline. Its keys, in
  order: observations_version, the
  string "1.0". observations, a list
  of objects, one per exercised event,
  each carrying rule (the rule's exact
  text), kind (followed, ignored, or
  misreading), and quote (the word
  tape, the tape's canonical form 1
  digest, the word seq, and the
  event's seq, with a misreading's
  quote adding the word used and the
  tool actually used). scores, a list
  in rule order of objects carrying
  rule, shape (prohibit-tool,
  prohibit-path, ordering,
  required-tool, cap, first, or
  unmeasured for a rule no shape
  matches), tapes_exercised,
  tapes_total, events_exercised, and
  violations, all counts. unmeasured,
  the texts of the unmeasured rules.
  unmeasured_count, their count.
  unexercised, the texts of the
  measured rules no tape exercised.
  tapes, an object carrying read,
  scored, and excluded, the excluded
  a list of objects carrying file,
  reason, and defects. duplicates,
  the texts of rules stated more than
  once, and warnings, the parse
  warnings, stand after tapes, in
  that order, each present only when
  non-empty. The version's law:
  version "1.0" names exactly this
  shape; a change to the shape that a
  reader of "1.0" cannot absorb is a
  new version, never a silent edit of
  this one. UH-8 and UH-12a defer to
  bluepencil's BP-6 for the shape
  bluepencil consumes, and BP-6's text
  names the observations list and its
  entries; the version key and the
  rest of the document's keys stood
  specified nowhere until this item.
  Bluepencil reads the document
  through its observations key, so the
  added first key does not disturb
  the consuming side as it stands;
  the consuming half, reading and
  checking the version, lands in
  bluepencil's own round, not this
  one. The README's Status states the
  emitted version, and its first
  screen capture is regenerated to
  the new shape and verified
  byte-for-byte against a real run of
  the Quickstart. The version is
  pinned in tests/test_scoring.rs:
  the emitted document's first bytes
  are the version key and its parsed
  value is the string "1.0".
- UH-60. The differential harness
  gains two cases and a comparison
  rule, 15 cases and 134 steps in
  all, running clean against the
  repaired binary. The comparison
  rule carries UH-59's contracted
  split: compare strips the version
  line, and only the version line,
  from any document a side emits, so
  every twin comparison still asserts
  the version line is the only
  difference between the port's
  document and the oracle's. The
  frozen clock plant case runs both
  sides at pid 1 and at pid 250 under
  the fixed readings of UH-58 with
  the 65 computed names of the
  clock-only mix planted in both
  trees, and the twins agree, the
  plant inert on the repaired draw.
  The entropy source failure case
  runs both sides under the EACCES
  interposition of UH-58 and asserts
  the contracted split exactly: the
  oracle writes its baseline
  document, and the port refuses
  with the cannot-write line and the
  tree left exactly as seeded.
- UH-61. README records 9 of 100 only
  in the closure commit written after
  this round's three reviews, fixes,
  and owner verification.
- UH-62. Round 9's CodeRabbit review
  5819467864 carried two items, and
  both are discharged here on the
  UH-56 pattern. The Trivial finding
  named the new version test's temp
  directory left behind. The build
  lane dismissed it on the pull
  request as the suite's uniform
  pattern, and the standards review
  overturned that dismissal on the
  count of 37 accumulated roots and
  the fleet precedent that a round
  adding roots repairs them. The
  item was repaired in the repair
  commit 9c39dff9, where the helper
  returns a guard whose drop removes
  the directory at all 13 call
  sites, proven on both arms, the
  passing suite and a panicking
  test each leaving zero roots. The
  correction stands on the pull
  request as comment 6727640185.
  The review's second item, the
  Docstring Coverage recurrence at
  57.14 percent against 80.00
  percent in shell 6726437711, is
  dismissed on the basis UH-57
  states. UH-58 claims no collision
  freedom for its 32-bit suffix.
  The suffix is a plant resistance
  measure only, as WW-69 states for
  its own draw.
- UH-63. Round 9's second CodeRabbit
  review 5819827425, posted on the
  repair head 9c39dff9 after the
  first review's record had closed,
  carried one inline comment,
  4507950835, a Minor at README.md
  line 168: keep the closed-round
  count at 8 until the closure
  conditions are met. It is
  dismissed, and its ground is
  stated exactly. The line it names
  is the closure commit's line, and
  a closure commit takes effect on
  main only at the merge. Main at
  the round's base read 8 of 100,
  and it read 8 of 100 at every
  moment before the merge; the
  merge 3504b1ee landed only after
  the three reviews, the repair
  commit, the three delta reviews
  on the repair, and the owner's
  verification, as the landing
  comment 6727877771 records. No
  reader of main was ever shown 9
  of 100 before the conditions the
  line counts were met, and the
  line on main today is true.
  There is nothing to repair. The
  review's summary shell 6726437711
  repeats the item as its merge
  risk note and carries no second
  finding in it, and the remaining
  shell, issue comment 6726484655,
  states the action was not
  completed because the review was
  rate limited, and carries no
  findings.
- UH-64. The same review's body
  carries the failed Docstring
  Coverage pre-merge check a second
  time, in its prompt section, with
  no figure and no function named;
  the figure stands in the summary
  shell 6726437711 at 57.14 percent
  against 80.00 percent over 7
  functions, the item UH-62 already
  dismissed citing that shell. It
  is the same check on the same
  diff, and it is dismissed on the
  basis UH-57 states: it names no
  function, the repo carries no
  docstring configuration or
  threshold of its own, and the
  check applies the review tool's
  default profile, so there is no
  repo rule for it to enforce.
- UH-65. The observations document's
  emitting half, measured fresh
  against the Python oracle (the
  archive of 03658d9 at uh-oracle,
  its fixture blobs verified
  against main's tree before any
  cell was trusted; the port's
  emitting sources are
  blob-identical to the Round 9
  head's). At the fixture size the
  port's document is 2,463 bytes
  and the oracle's 2,430, and the
  port's document is the oracle's
  with exactly the version line
  inserted after the opening brace,
  in file and stdout modes alike.
  At realistic size (235 rules, 24
  tapes, 5,276 events) the document
  is 8,181,065 bytes, its first
  keys are observations_version and
  observations in that order, the
  parsed version is the string
  "1.0", and stripping the version
  line leaves the oracle's document
  byte for byte. No other byte
  differs from UH-59's law.
- UH-66. The draw's entropy posture,
  measured fresh. The 65-plant
  clock-only shape of UH-58 stays
  inert at both frozen readings of
  that item, 1,700,000,000 seconds
  and 123,456,789 nanoseconds at
  pid 1 and 1,800,000,000 seconds
  and 987,654,321 nanoseconds at
  pid 250: the write lands and the
  document is byte-identical to its
  unplanted baseline. Entropy
  failure refuses both ways it can
  arrive. With every open of
  /dev/urandom failing with EACCES
  the write refuses with the
  cannot-write line and the
  directory byte-identical as
  seeded, and with those opens
  redirected to a file holding five
  bytes, so the read succeeds but
  is short, the write refuses the
  same way with the directory as
  seeded; the short-read cell is
  new this round. The pre-epoch
  posture of UH-51 stands: the port
  refuses cleanly and the oracle
  writes, the contracted split.
- UH-67. The hearing surfaces least
  recently measured, measured
  fresh. The pick: shape
  classification and its order
  (UH-6a, UH-13b, UH-15), per-event
  exercise and violation counting
  with quote formation (UH-7a,
  UH-8a, UH-13a, UH-14a), and the
  inventory sections (UH-8b,
  UH-12a, UH-20). The ground: every
  dedicated measurement item from
  Round 4 onward measures the write
  seam (UH-25a through UH-53,
  UH-58) or the version key (UH-59,
  UH-60); these surfaces were last
  dedicated-measured in the Round 3
  port differential and since then
  only in the harness's fixed small
  cells. The fresh corpus of UH-65
  (235 rules, 27 tapes read and 24
  scored with 3 excluded, 5,276
  events) yields 234 score entries
  across all seven shapes (61
  prohibit-tool, 40 prohibit-path,
  30 ordering, 30 required-tool, 32
  cap, 20 first, 21 unmeasured)
  and 42,941
  observations (12,661 followed,
  6,008 ignored, 24,272
  misreading), with 21 unmeasured,
  100 unexercised, and 1 duplicate,
  and warnings stand empty on both
  sides, the key absent from both
  documents; the twins agree byte
  for byte once the version line is
  stripped. A grid of 20
  classification edge cells (the
  cap at 0, 1, and 18 digits, 18
  digits with leading zeros, the
  18-digit maximum, the 19-digit
  overflow, digits in another
  script, both at-most forms, the
  trailing-period arms, the
  first-step forms, and a lowercase
  non-match among them) agrees in
  all 20 cells. No conviction;
  nothing is repaired.
- UH-68. The differential harness
  stands at 15 cases and 134 steps,
  running clean against this
  round's build, and is unchanged
  this round: no case convicted, so
  no case was added.
- UH-69. README records 10 of 100
  only in the closure commit
  written after this round's three
  reviews, fixes, and owner
  verification.

## Round 11. The launch witness, the walk boundary, and the entropy read (UH-70 to UH-77)

- UH-70. The owed read-back of PR 12's
  CodeRabbit record, completed before this
  round's work began, on the UH-56 pattern.
  The record stands: zero reviews and zero
  review comments on the review endpoints,
  and four issue comments. The trigger
  (6759320681) carries nothing. The summary
  shell 6759322226, edited in place to its
  final form at 2026-11-10T05:39:37Z, stands
  in two parts. Its recent-review part
  (Run ID fa9a25c4-1532-4c54-85e4-394da91f7e61)
  reviews the pull request from the base
  894a7bd4 to the closure head 3f12ac78 over
  two files, CONTRACT.md and README.md, and
  its pre-merge checks stand at 4 passed and
  none failed: Description Check, Title
  check, Linked Issues check, and Out of
  Scope Changes check, each Passed. No
  Docstring Coverage failure stands in this
  shell, a change from Rounds 9 and 10.
  Its Merge Risk stands at Minimal, previous
  review 3f12a, its coverage naming the
  closure head 3f12ac78 as the covered
  commit, and its text states that the
  documentation and status update are ready
  to merge and that the count wording
  discrepancy does not affect behavior. Its
  later part (Run ID
  58d5dab4-93bd-4641-8bb3-4b9d88f754c3) is a
  rate limit notice, Review limit reached,
  covering the range from 3f12ac78 to the
  repair head 3a4ed402 over the one file
  CONTRACT.md, and it records that no
  actionable comments were generated in the
  recent review. The remaining bot shell,
  6759421759, states only that the action
  was not completed because the last commit
  was already reviewed; it carries no
  findings. The disposition: no actionable
  comment, no inline comment, and no failed
  check stands anywhere in PR 12's
  CodeRabbit record, so there is nothing to
  fix and nothing to dismiss, and the
  absence is the disposition. The Merge
  Risk note's count wording discrepancy is
  not a CodeRabbit finding: it carries no
  comment and no check, and the discrepancy
  it names is the UH-67 count sentence the
  owner's standards review found, repaired
  in 3a4ed402 before the merge and passed
  by both delta reviews, as the owner's
  landing comment 6760070827 records. The
  repair head 3a4ed402 was never reviewed
  by CodeRabbit; its review is the owner's,
  and this item rests on the whole record
  read to its ends, not on any merge-time
  read.
- UH-71. The fresh gate and the regression
  of UH-65 to UH-67, measured at the base
  (the Round 10 merge 3b0245e1, its tree
  verified blob for blob against the API
  tree before any cell was trusted). The
  oracle pairing stands as UH-65 verifies
  it: the archive of the Python final
  commit 03658d9, its five fixture blobs
  hashing to exactly the base tree's
  blobs, and its own suite passing 28.
  The gate at the base and again on this
  round's final tree: cargo test 33
  passed and 0 failed (4 unit, 24 scoring,
  5 shapes), clippy with warnings denied
  clean, fmt clean, and the codepoint scan
  at zero for both dashes. The Round 10
  battery rerun against this round's build
  passes every cell with its Round 10
  numbers unchanged: the fixture document
  at 2,463 bytes against the oracle's
  2,430 with exactly the version line
  inserted, the realistic corpus (235
  rules, 27 tapes read and 24 scored with
  3 excluded, 5,276 events) yielding the
  8,181,065-byte document and 42,941
  observations, the 65 clock-only plants
  inert at both frozen readings and pids,
  the entropy open refusal and short read
  refusals, the pre-epoch split, and the
  classification edge grid agreeing in
  all 20 cells.
- UH-72. The launch witness, measured
  fresh: the port's closed_at_launch read
  of /proc/self/fd and fdinfo (src/util.rs),
  a surface no earlier item contracts.
  Twin cells launch both sides with a
  standard stream closed at launch. The
  twins agree exactly, exit and surviving
  stream bytes alike, in every cell but
  one. Help with stdout closed lands on
  stderr at exit 0, and with stderr closed
  lands on stdout at exit 0. A parse error
  with stderr closed puts the usage line
  alone on stdout at exit 2, its error
  line lost on both sides; with both
  streams open the control puts usage and
  error on stderr at exit 2. An error line
  with stderr closed migrates to stdout at
  exit 1 in all three of its shapes: the
  missing rules file (error, no such rules
  file), the guard's refusal (error,
  unheard never writes to its inputs), and
  the cannot-write line naming its output.
  A successful score with stderr closed
  puts its document on stdout at exit 0,
  the port's document the oracle's with
  exactly the version line inserted. A
  stream aimed at /dev/null in the
  ordinary write-only way reads as present
  on both sides: help exits 0 and nothing
  reaches stderr. The one split: a score
  to stdout with stdout itself closed at
  launch. The port exits 1 silently,
  nothing on the surviving stream and no
  document anywhere; the oracle exits 1
  with a traceback on stderr, its
  sys.stdout standing as None at the write
  (AttributeError at the oracle cli.py's
  stdout write). The exits agree and no
  byte is emitted on either side; only the
  clothing differs, the crash clothing
  UH-17 already contracts. No conviction;
  nothing is repaired.
- UH-73. The resolver walk's budget,
  measured fresh at its boundary (UH-25a).
  A chain of nested symlink splices names
  the output. At 989 and at 990 splices
  both sides pass the guard and refuse at
  the write, byte-identical on both sides:
  exit 1 and the cannot-write line naming
  the spelled output, nothing landed; the
  cannot-write line is the evidence the
  write stage was reached, since the crash
  class wears no line. At 991 and at 992
  the guard's resolution itself fails, in
  the crash class of UH-17: the port exits
  1 silently and the oracle exits 1 under
  a RecursionError traceback, nothing
  landed on either side. The boundary
  stands exactly where UH-25a puts it:
  990 nested splices resolve, the 991st
  fails. A sequential spelling, two chains
  of 600 splices in one output path (1,200
  splices in total, no nesting deeper than
  600), passes the guard on both sides and
  refuses with the same byte-identical
  cannot-write line, so the budget counts
  nesting depth and not splices in total,
  as UH-25a states.
- UH-74. The entropy read's semantics,
  measured fresh (UH-58, UH-66), under a
  counting and shaping interposition on
  /dev/urandom. One file-mode write with
  no collision opens /dev/urandom exactly
  once and reads exactly 16 bytes in one
  read; a stdout-mode score opens it zero
  times, no candidate being drawn when no
  temp is created. A chunked source, its
  reads capped at five bytes per call
  against the real source, still lands the
  write, its document byte-identical to
  its baseline: the port's reads run 5, 5,
  5, and 1, summing to the candidate's 16
  bytes, so a short read that is not the
  end of the source is absorbed by the
  read's own looping, and only the
  end-of-source short reads of UH-66
  refuse. The refusal arm takes one more
  shape: opens redirected to a directory
  succeed at the open and fail at the read
  (the counting log records one open and
  one read returning -1), and the write
  refuses with the cannot-write line and
  the directory byte-identical as seeded.
  An empty source, zero bytes, refuses on
  the same arm as UH-66's five-byte file.
  The redraw path's open count stands
  unmeasured: a collision cannot be forced
  against an entropy draw from outside the
  process, so no cell counts a second
  candidate's opens, and this item claims
  none.
- UH-75. The document's remaining joints
  of UH-65 and UH-67, measured fresh. At
  realistic size in stdout mode (the
  corpus of UH-71) the port's stdout
  document is byte-identical to its own
  file document at 8,181,065 bytes, and
  stripping its version line leaves the
  oracle's stdout document byte for byte;
  UH-65 measured the stdout agreement at
  the fixture size only, and it stands at
  realistic size too. A warnings-present
  corpus, a rules file carrying a
  duplicate rule and an unclosed fence,
  agrees between the twins byte for byte
  once the version line is stripped. Its
  document's keys run in UH-59's order
  with the two conditional keys live and
  trailing in their stated order,
  duplicates then warnings: duplicates
  carries the one repeated text, and
  warnings carries the one warning, the
  unclosed fence at its line with the rest
  of the file read as code. UH-67's fresh
  corpus carried warnings empty on both
  sides with the key absent; the key's
  present shape is measured here.
- UH-76. The differential harness stands
  at 15 cases and 134 steps, running clean
  against this round's build, and is
  unchanged this round: no case convicted,
  so no case was added.
- UH-77. README records 11 of 100 only in
  the closure commit written after this
  round's three reviews, fixes, and owner
  verification.

## Round 12. The read-back, the tape directory's enumeration, and the degenerate inputs (UH-78 to UH-82)

- UH-78. The owed read-back of PR 13's
  CodeRabbit record, read back whole
  through the API. PR 13 stands merged
  at cf4858f6, its parents 3b0245e1 and
  the closure head 1bf2c5ae, the merge
  tree 2c34dc67 identical to the
  reviewed head tree, and the README
  on main recording 11 of 100. The
  body stands in its final patched
  form at 17,819 bytes, the bot's
  release-notes appendix at 689 bytes
  preserved byte for byte through
  both completion lane patches, its
  corrected CI attribution naming
  both hosted runs on the closure
  head and none on the slice head.
  The census at this read-back: four
  issue comments, zero reviews, zero
  review comments. Three comments
  stood at landing (the trigger, the
  summary shell, and the follow-up);
  the fourth is the owner's landing
  comment 6945325111 itself, posted
  after the merge, and no CodeRabbit
  comment was posted after the
  landing, so nothing post-landing
  stands to disposition. The shell
  6804891086 in the form standing at
  this read-back is 10,646 characters,
  last edited 2026-11-17T05:33:00Z,
  its coverage naming the closure
  head 1bf2c5ae as both source and
  covered commit, pre-merge checks
  at 4 passed and none failed (Title,
  Linked Issues, Out of Scope,
  Description), Merge Risk at
  Minimal, Run ID
  6e42fa9a-c988-45ee-9012-a7a01f857686,
  no Docstring Coverage row, and the
  sentence that no actionable
  comments were generated in the
  recent review. The completion lane
  first recorded the shell at 10,642
  characters last edited
  2026-11-11T19:15:13Z; it was edited
  once more, four characters longer,
  with every disposition-bearing
  element unchanged. The follow-up
  6805054660 states only that the
  action was not completed because
  the last commit was already
  reviewed. There is nothing to fix
  and nothing to dismiss, and the
  absence is the disposition. The
  landing comment closes the
  battery11 X989 and X990 question
  on the reviews' evidence: the two
  cells were the completion lane's
  own mis-specification, UH-73
  stands as written, and no repair
  round is owed. Two observations
  the landing comment charges are
  dispositioned here. First, UH-73's
  text does not spell its output
  construction; this round's
  measurement family does not touch
  the resolver walk, so the
  observation is carried by name:
  the head-spelling posture (a head
  spelling replaces the chain's head
  link itself and lands at exit 0 on
  both sides; a through-chain
  spelling refuses at the write; the
  guard resolves through 990 splices
  and fails at the 991st under every
  construction) stands on the Round
  11 reviews' reproduction,
  uncontracted by any item, and is
  owed to the next round whose
  family touches the walk. Second,
  UH-77's closure form: the closure
  commit precedes the reviews, as in
  Round 10 and Round 11, and the
  substance is satisfied because
  the owner merges only after the
  reviews; this round's closure
  item UH-82 follows the honest
  form and says so in its own text.
- UH-79. The tape directory's
  enumeration and the degenerate
  inputs, measured fresh against
  the Python oracle, a surface no
  earlier item contracts: UH-5
  names the inputs, UH-10 the
  filename order, and UH-5a the
  subset checks a file must pass
  once read, but the candidate set
  of a directory and the degenerate
  inputs stood unmeasured. Every
  regular file in the directory is
  a candidate, whatever its name:
  a plain-text file is read and
  excluded as not valid JSON, and
  valid tapes under a name with no
  extension, a text extension, a
  dotfile name, an uppercase JSON
  extension, and a name holding a
  space are all read and scored;
  the extension is never consulted.
  Subdirectories are skipped
  silently, including one named
  like a tape. Symlinks are
  followed both out of the
  directory and into it, with no
  path identity anywhere in the
  document: three read, three
  scored, nine observations; a
  broken symlink is skipped
  silently. The filename order is
  codepoint order (0bad.json,
  10.json, 2.json, B.json, a.json,
  z.json, é.json), identical for
  forward and reverse creation
  orders, the malformed 0bad.json
  excluded for its own defect, six
  observations in all. The
  degenerate inputs score cleanly:
  an empty tape directory reads
  zero, scores six, and leaves
  five unexercised; a zero-event
  tape is excluded as not a valid
  tape with the defect that events
  must hold at least one event; an
  empty rules file and a
  headings-only rules file both
  produce the minimal 176-byte
  document with zero scores and
  zero observations. The same
  content under two names is
  scored twice, once per name,
  with no deduplication, and file
  mode with an output path outside
  the tapes directory agrees byte
  for byte. The twins agreed in
  every cell: exit, stderr, the
  input tree untouched, and the
  document byte for byte once the
  port's version line is stripped.
  No conviction; nothing is
  repaired.
- UH-80. The fresh gate and the
  regression of UH-65 to UH-67 and
  UH-72 to UH-75, measured at the
  base (the Round 11 merge
  cf4858f6, its tree verified blob
  for blob against the API tree
  before any cell was trusted). The
  oracle pairing stands as UH-65
  verifies it: the archive of the
  Python final commit 03658d9, its
  five fixture blobs hashing to
  exactly the base tree's blobs,
  and its own suite passing 28.
  The gate at the base and again on
  this round's final tree: cargo
  test 33 passed and 0 failed (4
  unit, 24 scoring, 5 shapes),
  clippy with warnings denied
  clean, fmt clean, and the
  codepoint scan at zero for both
  dashes. The regression batteries
  stand as they stood. battery10
  passes whole: the fixture and
  realistic version shapes (the
  realistic corpus at 235 rules,
  24 tapes, 5,276 events, and
  42,941 observations over an
  8,181,065-byte document), the
  launch witness cells, and the
  classification edge grid at 20
  of 20. battery11 passes 18 cells
  across six byte-identical runs,
  and its two remaining cells are
  read as the settlement of
  UH-78's read-back, not as a new
  conviction: X989 and X990 still
  carry the Round 11 instrument's
  refusal expectation, and both
  arms instead land the write by
  head-link replacement at exit 0,
  the tree changed at the head
  link alone, while X991 and X992
  stand in the crash class and the
  sequential-splice cell stands as
  contracted.
- UH-81. The differential harness
  stands at 15 cases and 134 steps,
  running clean against this
  round's build (0 failures, the
  build's sha256 verified identical
  at the harness's standing path),
  and is unchanged this round: no
  case convicted, so no case was
  added.
- UH-82. README records 12 of 100
  only in the closure commit. The
  closure commit is written before
  this round's three reviews, in
  the standing form of UH-69 and
  UH-77, and the record takes
  effect only when the owner
  merges after the reviews, fixes,
  and owner verification.
## Round 13. The read-back, the standing regression, and the rules file's byte surface (UH-83 to UH-87)

- UH-83. The owed read-back of PR 14's
  record, read back whole through the
  API. PR 14 stands merged at 1942cb39,
  its single parent cf4858f6, the merge
  tree 082c2b7f identical to the
  reviewed closure head tree, and the
  README on main recording 12 of 100.
  The body stands in its final form at
  12,199 characters, the bot's
  release-notes appendix at 3,497 bytes
  preserved, the owner completion
  record appended to it with the three
  reviews APPROVE on every axis. The
  census at this read-back: six issue
  comments, zero reviews, zero review
  comments. Five comments stood at
  landing (the Trunk merged note, the
  summary shell, the trigger, the
  follow-up, and the lane's merge
  request); the sixth is the owner's
  landing comment 7033219359 itself,
  posted after the merge, and no
  CodeRabbit comment was posted after
  the landing, so nothing post-landing
  stands to disposition. The shell
  7030237352 in its true final form at
  this read-back is 11,067 characters,
  last edited 2026-11-20T04:20:22Z, its
  coverage naming the closure head
  da854cbf as both source and covered
  commit, pre-merge checks passed,
  Merge Risk at Minimal, Run ID
  d90fa258-06e3-43b4-b5e5-76ae55609a84,
  and the sentence that no actionable
  comments were generated in the recent
  review. The build lane first recorded
  the shell at 11,065 characters; it
  was edited once more, two characters
  longer, with every
  disposition-bearing element
  unchanged, and the owner record
  states it at 11,067. Its one style
  observation, the title long at 126
  characters with the verdict
  unchanged, stands recorded in the
  body. The follow-up 7030297124 states
  only that the action was not
  completed because the last commit was
  already reviewed. There is nothing to
  fix and nothing to dismiss, and the
  absence is the disposition. This item
  also contracts UH-79's family
  enumeration by name, in the standing
  erratum shape the landing comment
  charges. UH-79's contracted family is
  sixteen cells, N1 to N16. The banked
  instrument's CELLS table holds
  fifteen entries, and two of them
  split in the running: N8 runs as a
  forward build, a reversed build, and
  a creation-order-free comparison, and
  N11 runs as an empty rules file and a
  headings-only rules file, so the
  battery's log measures eighteen PASS
  lines across fifteen distinct cells,
  and FAILURES: 0 is the battery's own
  summary. Two cells the design prose
  never names stand contracted in the
  instrument before any run: N15, a
  valid tape under a name holding a
  space, read and scored like any
  regular file; and N16, file mode with
  an output path outside the tapes
  directory, agreeing byte for byte
  with stdout mode. The sixteenth
  contracted cell, N14, a directory
  named exactly like a tape file, was
  folded into N5's subdirectory cell by
  contraction before any run: it has no
  run of its own, and its posture is
  the one UH-79's prose states, that
  subdirectories are skipped silently,
  including one named like a tape. No
  cell was added after its results were
  known, and no measurement is wrong;
  the enumeration stands contracted
  here by name, and no tree change was
  owed.
- UH-84. The standing regression, in
  the contracted forms, measured at the
  base (the Round 12 merge 1942cb39,
  its tree verified blob for blob
  against the API tree before any cell
  was trusted). The oracle pairing
  stands as UH-65 verifies it: the
  archive of the Python final commit
  03658d9, tree ffa48f27, verified blob
  for blob against the driven copy at
  this round's hand, and its own suite
  passing 28. The gate at the base and
  again on this round's final tree:
  cargo test 33 passed and 0 failed (4
  unit, 24 scoring, 5 shapes), clippy
  with warnings denied clean, fmt
  clean, from untruncated captures at
  both trees, and the two builds
  byte-identical. battery10 passes
  whole: ALL PASS, the realistic corpus
  at 235 rules, 24 tapes, 5,276
  events, and 42,941 observations over
  an 8,181,065-byte document.
  battery11 stands at its settled
  posture: 18 PASS, and exactly the two
  settled cells X989 and X990 failing
  against the Round 11 instrument's
  refusal expectation while both arms
  land the write by head-link
  replacement at exit 0, read as the
  settled mis-specification from PR
  13's landing, not a conviction;
  X991 and X992 stand in the crash
  class and the sequential-splice cell
  stands as contracted. battery12
  stands whole at UH-79's dispositions:
  eighteen PASS lines, FAILURES: 0.
  The differential harness stands at 15
  cases and 134 steps, running clean
  against this round's build (0
  failures, the build's sha256 verified
  identical at the harness's standing
  path), the harness file unmodified,
  and is unchanged this round: no case
  convicted, so no case was added. The
  Quickstart capture reproduces the
  README's first-screen document byte
  for byte at 1,687 bytes, exit 0, from
  the synthetic rules against the
  synthetic tape.
- UH-85. The rules file's byte surface,
  measured fresh against the Python
  oracle, a surface no earlier item
  contracts: the contract holds no
  count for a byte order mark, a
  carriage return, or a line ending,
  and Round 12's rules cells varied
  only the inventory's content at plain
  line-feed bytes. Both readers decode
  the rules file as utf-8-sig and split
  it under the interpreter's splitlines
  discipline, and the twins agreed in
  every cell: exit, stderr, the input
  tree untouched, and the document byte
  for byte once the port's version line
  is stripped. A leading byte order
  mark, carriage-return line endings,
  carriage-return-plus-line-feed
  endings, a missing final newline, and
  the mark and the paired endings
  together each reproduce the control's
  document byte for byte on both arms:
  the mark is stripped at decode, each
  ending is one boundary, and a missing
  final boundary leaves the last line
  whole. Bytes that are not valid UTF-8
  refuse on both arms at exit 1, with
  empty stdout and the one stderr line
  naming the cannot-read rules file. A
  file holding only the byte order mark
  decodes to the empty text and scores
  the minimal 176-byte document, zero
  scores and zero observations, the
  tape read and scored once. The family
  ran in stdout mode only and never
  named an output, so it does not touch
  the resolver walk. No conviction;
  nothing is repaired.
- UH-86. UH-73's text does not spell
  its output construction; this round's
  measurement family does not touch the
  resolver walk, so the observation is
  carried by name again: the
  head-spelling posture (a head spelling
  replaces the chain's head link itself
  and lands at exit 0 on both sides; a
  through-chain spelling refuses at the
  write; the guard resolves through 990
  splices and fails at the 991st under
  every construction) stands on the
  Round 11 reviews' reproduction,
  uncontracted by any item, and is owed
  to the next round whose family touches
  the walk.
- UH-87. README records 13 of 100
  only in the closure commit. The
  closure commit is written before
  this round's three reviews, in the
  standing form of UH-69, UH-77, and
  UH-82, and the record takes effect
  only when the owner merges after the
  reviews, fixes, and owner
  verification.

## Round 14. The read-back, the standing regression, and the tape file's byte surface (UH-88 to UH-92)

- UH-88. The owed read-back of PR 16's
  record, read back whole through the
  API. PR 16 stands merged at 68b1fe02,
  its single parent 1942cb39, the merge
  tree 9e58e1f9 identical to the
  reviewed closure head tree, and the
  README on main recording 13 of 100.
  The body stands in its final form at
  13,191 characters, the bot's
  release-notes appendix at 3,327 bytes
  from its marker, the owner completion
  record appended to it with the three
  reviews APPROVE on every axis. The
  census at this read-back: four issue
  comments, zero reviews, zero review
  comments. Three comments stood at
  landing (the Trunk merged note, the
  summary shell, and the lane's merge
  request); the fourth is the owner's
  landing comment 7046560634 itself,
  posted after the merge, and no
  CodeRabbit comment was posted after
  the landing, so nothing post-landing
  stands to disposition. The shell
  7043992738 in its true final form at
  this read-back is 11,311 characters,
  last edited 2026-11-20T16:19:39Z, its
  coverage naming the closure head
  00e4493d as both source and covered
  commit, pre-merge checks at 4 passed
  and none failed, Merge Risk at
  Minimal, Run ID
  cbd79e54-61be-4888-b9db-f8454dc177d7,
  and the sentence that no actionable
  comments were generated in the recent
  review. The build lane first recorded
  the shell at 11,309 characters in the
  body; the owner record states it
  re-rendered to 11,311 characters, two
  characters longer, with every
  disposition-bearing element
  unchanged, and this read-back
  confirms 11,311 as its true final
  form. Its walkthrough carries two
  en dash characters in its item
  ranges, in bot-generated text the
  lane cannot edit, as the owner record
  states. Its one style observation,
  the title generic in its framing with
  the verdict unchanged, stands
  recorded in the body. There is
  nothing to fix and nothing to
  dismiss, and the absence is the
  disposition. This item also contracts
  the two prose errata from Round 13's
  reviews by name, in the standing
  erratum shape the landing comment
  charges. First, the UH-83 summary
  sentence's runs-and-lines conflation:
  the body's summary sentence said N8
  and N11 each split into two runs for
  eighteen PASS lines. The exact split,
  as UH-83's own text states it: N8
  runs as a forward build, a reversed
  build, and a creation-order-free
  comparison, two twin runs plus a
  third PASS line, the comparison
  report; and N11 runs as an empty
  rules file and a headings-only rules
  file, two runs. Fifteen table entries
  plus two extra N8 lines and one extra
  N11 line give eighteen PASS lines
  across fifteen distinct cells, and
  the eighteen-line total matches the
  battery12 log line for line. Second,
  UH-85's novelty sentence scoped
  against UH-22: UH-85's sentence said
  the rules file's byte surface is a
  surface no earlier item contracts.
  Scoped exactly, UH-22 already
  contracts the decode discipline
  itself, that the rules file decodes
  as utf-8-sig and a read or decode
  failure is the named cannot-read
  refusal, and UH-85's cell R7
  re-measures that refusal twin-wise.
  UH-85's fresh part stands as its
  byte-surface counts, that the base
  contract held no count for a byte
  order mark, a carriage return, or a
  line ending, and its measured matter,
  mark stripping equivalence and the
  carriage-return, line-feed, and
  paired-ending boundary behavior,
  twin-measured. No measurement is
  wrong in either erratum; the
  corrections stand contracted here by
  name, and no tree change was owed.
- UH-89. The standing regression, in
  the contracted forms, measured at the
  base (the Round 13 merge 68b1fe02,
  its tree verified blob for blob
  against the API tree before any cell
  was trusted). The oracle pairing
  stands as UH-65 verifies it: the
  archive of the Python final commit
  03658d9, tree ffa48f27, verified blob
  for blob against the driven copy at
  this round's hand, and its own suite
  passing 28. The gate at the base and
  again on this round's final tree:
  cargo test 33 passed and 0 failed (4
  unit, 24 scoring, 5 shapes), clippy
  with warnings denied clean, fmt
  clean, from untruncated captures at
  both trees, and the two builds
  byte-identical. battery10 passes
  whole: ALL PASS, the realistic corpus
  at 235 rules, 24 tapes, 5,276
  events, and 42,941 observations over
  an 8,181,065-byte document.
  battery11 stands at its settled
  posture: 18 PASS, and exactly the two
  settled cells X989 and X990 failing
  against the Round 11 instrument's
  refusal expectation while both arms
  land the write by head-link
  replacement at exit 0, read as the
  settled mis-specification from PR
  13's landing, not a conviction;
  X991 and X992 stand in the crash
  class and the sequential-splice cell
  stands as contracted. battery12
  stands whole at UH-79's dispositions
  as contracted in UH-83: eighteen PASS
  lines, FAILURES: 0. battery13 stands
  whole at UH-85's dispositions: R1 to
  R8 all PASS with the variants-equal-
  control cross-check, FAILURES: 0. The
  differential harness stands at 15
  cases and 134 steps, running clean
  against this round's build (0
  failures, the build's sha256 verified
  identical at the harness's standing
  path), the harness file unmodified,
  and is unchanged this round: no case
  convicted, so no case was added. The
  Quickstart capture reproduces the
  README's first-screen document byte
  for byte at 1,687 bytes, exit 0, from
  the synthetic rules against the
  synthetic tape.
- UH-90. The tape file's byte surface,
  measured fresh against the Python
  oracle, a surface no earlier item
  contracts in its scoped form: the
  contract holds no byte-order-mark,
  carriage, or line-ending count for a
  tape file, Round 13 measured the
  rules file's byte surface, and Round
  12 measured the tape directory's
  candidacy and the degenerate inputs
  at plain shipped bytes. Both tape
  readers decode the tape file as plain
  utf-8, not utf-8-sig, and both feed
  the decoded text to a strict JSON
  reader for which a leading byte order
  mark is its own refusal before any
  scanning, while the JSON whitespace
  both readers skip is exactly space,
  tab, line feed, and carriage return.
  The twins agreed in every cell: exit,
  stderr, the input tree untouched, and
  the document byte for byte once the
  port's version line is stripped.
  Carriage-return-plus-line-feed
  endings, carriage-return endings
  alone, and a missing final newline
  each reproduce the control's document
  byte for byte on both arms, the tape
  read and scored once: each ending
  byte between JSON tokens is
  whitespace, and a missing final
  whitespace byte leaves the value
  whole. A leading byte order mark, the
  mark with paired endings together,
  and a file holding only the mark each
  exclude the tape on both arms at exit
  0 with the one reason that the file
  is not valid JSON and no defects, one
  tape read and zero scored, and the
  three documents equal each other on
  each arm and across arms. Bytes that
  are not valid UTF-8 exclude the tape
  on both arms at exit 0 with the one
  reason that the file is not valid
  UTF-8 and no defects, its document
  equal to the mark document except
  for the exclusion's reason alone. The
  family ran in stdout mode only and
  never named an output, so it does not
  touch the resolver walk. No
  conviction; nothing is repaired.
- UH-91. UH-73's text does not spell
  its output construction; this round's
  measurement family does not touch the
  resolver walk, so the observation is
  carried by name again: the
  head-spelling posture (a head spelling
  replaces the chain's head link itself
  and lands at exit 0 on both sides; a
  through-chain spelling refuses at the
  write; the guard resolves through 990
  splices and fails at the 991st under
  every construction) stands on the
  Round 11 reviews' reproduction,
  uncontracted by any item, and is owed
  to the next round whose family touches
  the walk.
- UH-92. README records 14 of 100
  only in the closure commit. The
  closure commit is written before
  this round's three reviews, in the
  standing form of UH-69, UH-77, UH-82,
  and UH-87, and the record takes
  effect only when the owner merges
  after the reviews, fixes, and owner
  verification.

## Round 15. The read-back, the standing regression, and the tape file's value-shape surface (UH-93 to UH-97)

- UH-93. The owed read-back of PR 18's
  record, read back whole through the
  API. PR 18 stands merged at
  2cfab7cf, its single parent
  68b1fe02, the merge tree 07648ecf
  identical to the reviewed closure
  head tree, and the README on main
  recording 14 of 100. The body stands
  in its final form at 12,280
  characters, the lane body at 9,773
  characters with the bot's
  release-notes appendix at 486 bytes
  from its marker, the owner
  completion record appended to it
  with the three reviews APPROVE on
  every axis. The census at this
  read-back: four issue comments, zero
  reviews, zero review comments. Three
  comments stood at landing (the Trunk
  merged note, the summary shell, and
  the lane's merge request); the
  fourth is the owner's landing
  comment 7048711044 itself, posted
  after the merge, and no CodeRabbit
  comment was posted after the
  landing, so nothing post-landing
  stands to disposition. The shell
  7046979655 in its true final form at
  this read-back is 11,312 characters,
  last edited 2026-11-20T18:11:35Z,
  its change assessment naming the
  closure head ecdd216f, pre-merge
  checks at 4 passed and none failed,
  Merge Risk at Minimal, Run ID
  4884b237-6eb8-488c-b17d-71dbdb38c309,
  and the sentence that no actionable
  comments were generated in the
  recent review. The build lane first
  recorded the shell at 11,310
  characters in the body; the owner
  record states it re-rendered to
  11,312 characters, two characters
  longer, with every
  disposition-bearing element
  unchanged, and this read-back
  confirms 11,312 as its true final
  form. Its one style observation, the
  title long at 146 characters and
  using an internal term with the
  verdict unchanged, stands recorded
  in the body. There is nothing to fix
  and nothing to dismiss, and the
  absence is the disposition. This
  item also contracts the citation
  repair from Round 14's spec review
  by name, in the standing erratum
  shape the landing comment charges.
  UH-90's novelty sentence scoped its
  claim by counts and by the Round 12
  and Round 13 distinctions but did
  not name UH-19. Scoped exactly,
  UH-19 already contracts the tape
  decode discipline itself, that tape
  bytes decode as strict UTF-8 with no
  signature stripping, a decode
  failure names the file not valid
  UTF-8, and an unreadable file cannot
  be read, and UH-90's cell T7
  re-measures that refusal twin-wise;
  UH-19 is the tape analogue of UH-22,
  whose scoping for the rules side
  UH-88 contracts. UH-90's fresh part
  stands as its byte-surface counts,
  that the base contract held no
  byte-order-mark, carriage, or
  line-ending count for a tape file,
  and its measured matter, the mark as
  a JSON refusal before any scanning
  and the carriage-return, line-feed,
  and paired-ending bytes as JSON
  whitespace between tokens,
  twin-measured. UH-90's scoped claim
  and figures stand as written; the
  citation alone was owed, no
  measurement is wrong, and no tree
  change was owed. - UH-94. The
  standing regression, in the
  contracted forms, measured at the
  base (the Round 14 merge 2cfab7cf,
  its tree verified blob for blob
  against the API tree before any cell
  was trusted). The oracle pairing
  stands as UH-65 verifies it: the
  archive of the Python final commit
  03658d9, tree ffa48f27, verified
  blob for blob against the driven
  copy at this round's hand, and its
  own suite passing 28. The gate at
  the base and again on this round's
  final tree: cargo test 33 passed and
  0 failed (4 unit, 24 scoring, 5
  shapes), clippy with warnings denied
  clean, fmt clean, from untruncated
  captures at both trees, and the two
  builds byte-identical. battery10
  passes whole: ALL PASS, the
  realistic corpus at 235 rules, 24
  tapes, 5,276 events, and 42,941
  observations over an 8,181,065-byte
  document. battery11 stands at its
  settled posture: 18 PASS, and
  exactly the two settled cells X989
  and X990 failing against the Round
  11 instrument's refusal expectation
  while both arms land the write by
  head-link replacement at exit 0,
  read as the settled
  mis-specification from PR 13's
  landing, not a conviction; X991 and
  X992 stand in the crash class and
  the sequential-splice cell stands as
  contracted. battery12 stands whole
  at UH-79's dispositions as
  contracted in UH-83: eighteen PASS
  lines, FAILURES: 0. battery13 stands
  whole at UH-85's dispositions: R1 to
  R8 all PASS with the
  variants-equal-control cross-check,
  FAILURES: 0. battery14 stands whole
  at UH-90's dispositions: T1 to T8
  all PASS with both cross-checks,
  FAILURES: 0. The differential
  harness stands at 15 cases and 134
  steps, running clean against this
  round's build (0 failures, the
  build's sha256 verified identical at
  the harness's standing path), the
  harness file unmodified, and is
  unchanged this round: no case
  convicted, so no case was added. The
  Quickstart capture reproduces the
  README's first-screen document byte
  for byte at 1,687 bytes, exit 0,
  from the synthetic rules against the
  synthetic tape. - UH-95. The tape
  file's value-shape surface, measured
  fresh against the Python oracle: how
  a file that is valid UTF-8 and valid
  JSON but not a valid tape is
  excluded. Its novelty stands scoped
  against its standing neighbours by
  name: UH-5a defines the tape subset
  the format checks enforce, as a
  definition; UH-19 contracts the
  decode and reader refusals before
  any defect is computed; UH-20
  contracts the defect computation's
  order and phrases, as the
  computation's statement; UH-79
  measured the tape directory's
  candidacy and the degenerate inputs,
  among them a zero-event tape, at
  plain shipped constructions. No
  earlier item contracts the
  twin-measured exclusion documents
  for this shape lattice, and the
  defect phrases and order below are
  UH-20's, re-measured, not new. Every
  varied file parses on both arms, so
  no UH-19 refusal fires; the twins
  agreed in every cell: exit, stderr,
  the input tree untouched, and the
  document byte for byte once the
  port's version line is stripped. A
  top-level array and a top-level
  string each exclude the tape on both
  arms at exit 0 with the one reason
  that the file is not a valid tape
  and the one defect that the tape is
  not an object, and the two documents
  equal each other on each arm and
  across arms. An empty object
  excludes with three defects in the
  checks' order, tape_version is not
  1.0, run is not an object, and
  events must hold at least one event.
  A version field holding the JSON
  number 1.0 excludes with the one
  defect that tape_version is not 1.0;
  a run field holding an array
  excludes with the one defect that
  run is not an object; an events
  array holding a number excludes with
  the one defect that events[0] is not
  an object. An event with seq 7 and a
  kind outside the format enum
  excludes with two defects in order,
  events[0].seq is not 0 and
  events[0].kind is not in the format
  enum. A tool result answering a call
  id no earlier tool call used, with
  is_error as a string, excludes with
  two defects in order, the call id
  answers no earlier tool_call with
  the id rendered as CPython renders
  it, and events[0].is_error must be a
  boolean. Every exclusion records one
  tape read and zero scored, and the
  exclusion documents differ from each
  other only in the exclusion's
  defects array. The family ran in
  stdout mode only and never named an
  output, so it does not touch the
  resolver walk. No conviction;
  nothing is repaired. - UH-96.
  UH-73's text does not spell its
  output construction; this round's
  measurement family does not touch
  the resolver walk, so the
  observation is carried by name
  again: the head-spelling posture (a
  head spelling replaces the chain's
  head link itself and lands at exit 0
  on both sides; a through-chain
  spelling refuses at the write; the
  guard resolves through 990 splices
  and fails at the 991st under every
  construction) stands on the Round 11
  reviews' reproduction, uncontracted
  by any item, and is owed to the next
  round whose family touches the walk.
  - UH-97. README records 15 of 100
  only in the closure commit. The
  closure commit is written before
  this round's three reviews, in the
  standing form of UH-69, UH-77,
  UH-82, UH-87, and UH-92, and the
  record takes effect only when the
  owner merges after the reviews,
  fixes, and owner verification.

## Round 16. The read-back, the standing regression, and the rules file's line-boundary surface (UH-98 to UH-102)

- UH-98. The owed read-back of PR 20's
  record, read back whole through the
  API. PR 20 stands merged at 5f1a7bc6,
  its single parent 2cfab7cf, the merge
  tree f7c1edb4 identical to the
  reviewed closure head tree, and the
  README on main recording 15 of 100.
  The body stands in its final form at
  12,949 characters, the lane body at
  10,107 characters with the bot's
  release-notes appendix at 588
  characters from its marker at char
  9,519, the owner completion record
  appended to it (2,842 characters with
  its leading blank lines, its heading
  at char 10,109) with the three
  reviews APPROVE on every axis. The
  census at this read-back: four issue
  comments, zero reviews, zero review
  comments. Three comments stood at the
  owner record (the Trunk merged note,
  the summary shell, and the lane's
  merge request); the fourth is the
  owner's landing comment 7053312318
  itself, posted after the merge, and
  no CodeRabbit comment was posted
  after the landing, so nothing
  post-landing stands to disposition.
  The shell 7051040137 in its true
  final form at this read-back is
  11,312 characters, last edited
  2026-11-20T21:31:28Z, its change
  assessment naming the closure head
  f24d8134, pre-merge checks at 4
  passed and none failed, Merge Risk
  at Minimal, Run ID
  e5ac1af9-e0f9-43ac-a99d-b0e67d37c1b8,
  and the sentence that no actionable
  comments were generated in the recent
  review. The build lane first recorded
  the shell at 11,310 characters in the
  body at its earlier edited stamp; the
  owner record states it at 11,312
  characters, two characters longer,
  with every disposition-bearing
  element unchanged, and this read-back
  confirms 11,312 as its true final
  form. Its one style observation, the
  title long and dense at 173
  characters with the verdict
  unchanged, stands recorded in the
  body. There is nothing to fix and
  nothing to dismiss, and the absence
  is the disposition.
- UH-99. The standing regression, in
  the contracted forms, measured at the
  base (the Round 15 merge 5f1a7bc6,
  its tree verified blob for blob
  against the API tree before any cell
  was trusted). The oracle pairing
  stands as UH-65 verifies it: the
  archive of the Python final commit
  03658d9, tree ffa48f27, verified blob
  for blob against the driven copy at
  this round's hand, and its own suite
  passing 28. The gate at the base and
  again on this round's final tree:
  cargo test 33 passed and 0 failed (4
  unit, 24 scoring, 5 shapes), clippy
  with warnings denied clean, fmt
  clean, from untruncated captures at
  both trees, and the two builds
  byte-identical. battery10 passes
  whole: ALL PASS, the realistic corpus
  at 235 rules, 24 tapes, 5,276
  events, and 42,941 observations over
  an 8,181,065-byte document.
  battery11 stands at its settled
  posture: 18 PASS, and exactly the two
  settled cells X989 and X990 failing
  against the Round 11 instrument's
  refusal expectation while both arms
  land the write by head-link
  replacement at exit 0, read as the
  settled mis-specification from PR
  13's landing, not a conviction;
  X991 and X992 stand in the crash
  class and the sequential-splice cell
  stands as contracted. battery12
  stands whole at UH-79's dispositions
  as contracted in UH-83: eighteen PASS
  lines, FAILURES: 0. battery13 stands
  whole at UH-85's dispositions: R1 to
  R8 all PASS with the variants-equal-
  control cross-check, FAILURES: 0.
  battery14 stands whole at UH-90's
  dispositions: T1 to T8 all PASS with
  both cross-checks, FAILURES: 0.
  battery15 stands whole at UH-95's
  dispositions: V1 to V9 all PASS with
  both cross-checks, FAILURES: 0. The
  differential harness stands at 15
  cases and 134 steps, running clean
  against this round's build (0
  failures, the build's sha256 verified
  identical at the harness's standing
  path), the harness file unmodified,
  and is unchanged this round: no case
  convicted, so no case was added. The
  Quickstart capture reproduces the
  README's first-screen document byte
  for byte at 1,687 bytes, exit 0, from
  the synthetic rules against the
  synthetic tape.
- UH-100. The rules file's
  line-boundary surface, measured fresh
  against the Python oracle, a surface
  no earlier item contracts in its
  scoped form: the contract holds no
  count for any line boundary beyond
  the LF, CR, and CRLF endings UH-85
  measured, Round 15 measured the tape
  file's value-shape surface, Round 14
  the tape file's byte surface, and
  Round 12 the tape directory's
  candidacy and the degenerate inputs
  at plain shipped constructions. Its
  novelty stands scoped against its
  standing neighbours by name: UH-22
  contracts the rules decode discipline
  itself, that the rules file decodes
  as utf-8-sig and a read or decode
  failure is the named cannot-read
  refusal, and UH-85's cell R7
  re-measures that refusal; UH-85's
  fresh part stands as its byte-surface
  counts and mark and ending behaviour
  at LF family bytes alone. Both rules
  readers split the decoded text under
  the interpreter's splitlines
  discipline, and the twins agreed in
  every cell: exit, stderr, the input
  tree untouched, and the document byte
  for byte once the port's version line
  is stripped. Every LF byte of the
  synthetic rules file replaced by a
  vertical tab, a form feed, a file
  separator, a group separator, a
  record separator, a next line, a line
  separator, or a paragraph separator
  each reproduces the control's
  document byte for byte on both arms,
  the tape read and scored once, six
  scores and one observation: each
  boundary scalar ends a line where the
  LF stood, and each varied file holds
  exactly the control's eight boundary
  encodings. The family ran in stdout
  mode only and never named an output,
  so it does not touch the resolver
  walk. No conviction; nothing is
  repaired.
- UH-101. UH-73's text does not spell
  its output construction; this round's
  measurement family does not touch the
  resolver walk, so the observation is
  carried by name again: the
  head-spelling posture (a head spelling
  replaces the chain's head link itself
  and lands at exit 0 on both sides; a
  through-chain spelling refuses at the
  write; the guard resolves through 990
  splices and fails at the 991st under
  every construction) stands on the
  Round 11 reviews' reproduction,
  uncontracted by any item, and is owed
  to the next round whose family touches
  the walk.
- UH-102. README records 16 of 100
  only in the closure commit. The
  closure commit is written before
  this round's three reviews, in the
  standing form of UH-69, UH-77, UH-82,
  UH-87, UH-92, and UH-97, and the
  record takes effect only when the
  owner merges after the reviews,
  fixes, and owner verification.

## Round 17. The read-back, the carried build reproduction discharged, the standing regression, and the rules file's structural surface (UH-103 to UH-108)

- UH-103. The owed read-back of PR 22's
  record, read back whole through the
  API. PR 22 stands merged at 042d4b29,
  its single parent 5f1a7bc6, the merge
  tree aa480376 identical to the
  reviewed closure head tree, and the
  README on main recording 16 of 100.
  The body stands in its final form at
  14,636 characters, the lane body at
  10,420 characters, the owner
  completion record appended to it
  (4,216 characters with its leading
  blank lines) with the three reviews
  APPROVE on every axis (spec one
  record-only Minor, standards one
  record-only Minor, red team no
  findings against the slice and one
  explicit limitation, the carried
  build reproduction this round
  discharges at UH-104). The census at
  this read-back: four issue comments,
  zero reviews, zero review comments.
  Three comments stood at the owner
  record (the Trunk merged note, the
  summary shell, and the lane's merge
  request); the fourth is the owner's
  landing comment 7057193223 itself,
  posted after the merge, and no
  CodeRabbit comment was posted after
  the landing, so nothing post-landing
  stands to disposition beyond the
  charges themselves. The shell
  7056728114 in its true final form at
  this read-back is 11,381 characters,
  last edited 2026-11-21T03:40:26Z, its
  change assessment naming the closure
  head cffdda6f, pre-merge checks at 4
  passed and none failed, Merge Risk
  at Minimal, Run ID
  a57de23f-c564-4ac4-bb2e-091b3b3b1ae8,
  and the sentence that no actionable
  comments were generated in the recent
  review. The build lane first recorded
  the shell at 11,379 characters in the
  body at its earlier edited stamp; the
  owner record states it at 11,381
  characters, two characters longer,
  with every disposition-bearing
  element unchanged, and this read-back
  confirms 11,381 as its true final
  form. Its one style observation, the
  title long at 135 characters with the
  verdict Passed, stands recorded in
  the body. There is nothing to fix and
  nothing to dismiss, and the absence
  is the disposition.
- UH-104. The carried independent-build
  reproduction, discharged by name
  against Round 16's red team
  limitation. The Round 16 red team's
  own builds never ran in its sitting:
  its ready runner probed for an open
  write window for 46 consecutive
  cycles and every probe file stood at
  zero bytes, so the independent-build
  confirmation that stood for five
  consecutive rounds was not counted
  for Round 16 and was carried to this
  round by name. At this round's hand
  the landed Round 16 tree, which is
  this round's base tree (042d4b29, its
  tree verified blob for blob against
  the API tree before any cell was
  trusted), is built fresh in the
  retry-hold shape inside this sitting
  under the build slot, at this lane's
  own target directory: cargo test 33
  passed and 0 failed (4 unit, 24
  scoring, 5 shapes), clippy with
  warnings denied clean, fmt clean,
  the build standing at sha256
  8ed5606c and 1,579,944 bytes, the
  same bytes the Round 16 lane built.
  battery16 runs whole at this hand
  beside battery15 and battery14 whole,
  each at its contracted dispositions
  with FAILURES: 0. The discharge
  stands on this build and these runs,
  at this hand, and on nothing carried
  from Round 16's logs.
- UH-105. The standing regression, in
  the contracted forms, measured at the
  base (the Round 16 merge 042d4b29,
  its tree verified blob for blob
  against the API tree before any cell
  was trusted). The oracle pairing
  stands as UH-65 verifies it: the
  archive of the Python final commit
  03658d9, tree ffa48f27, verified blob
  for blob against the driven copy at
  this round's hand, and its own suite
  passing 28. The gate at the base and
  again on this round's final tree:
  cargo test 33 passed and 0 failed (4
  unit, 24 scoring, 5 shapes), clippy
  with warnings denied clean, fmt
  clean, from untruncated captures at
  both trees, and the two builds
  byte-identical. battery10 passes
  whole: ALL PASS, the realistic corpus
  at 235 rules, 24 tapes, 5,276
  events, and 42,941 observations over
  an 8,181,065-byte document.
  battery11 stands at its settled
  posture: 18 PASS, and exactly the two
  settled cells X989 and X990 failing
  against the Round 11 instrument's
  refusal expectation while both arms
  land the write by head-link
  replacement at exit 0, read as the
  settled mis-specification from PR
  13's landing, not a conviction;
  X991 and X992 stand in the crash
  class and the sequential-splice cell
  stands as contracted. battery12
  stands whole at UH-79's dispositions
  as contracted in UH-83: eighteen PASS
  lines, FAILURES: 0. battery13 stands
  whole at UH-85's dispositions: R1 to
  R8 all PASS with the variants-equal-
  control cross-check, FAILURES: 0.
  battery14 stands whole at UH-90's
  dispositions: T1 to T8 all PASS with
  both cross-checks, FAILURES: 0.
  battery15 stands whole at UH-95's
  dispositions: V1 to V9 all PASS with
  both cross-checks, FAILURES: 0.
  battery16 stands whole at UH-100's
  dispositions: L1 to L9 all PASS with
  both cross-checks, FAILURES: 0. The
  differential harness stands at 15
  cases and 134 steps, running clean
  against this round's build (0
  failures, the build's sha256 verified
  identical at the harness's standing
  path), the harness file unmodified,
  and is unchanged this round: no case
  convicted, so no case was added. The
  Quickstart capture reproduces the
  README's first-screen document byte
  for byte at 1,687 bytes, exit 0, from
  the synthetic rules against the
  synthetic tape.
- UH-106. The rules file's structural
  surface, measured fresh against the
  Python oracle, a surface no earlier
  item contracts in its scoped form:
  the contract holds no count for a
  checkbox, a marker form, a fenced or
  comment block, a setext heading, a
  duplicate rule, or an unclosed fence
  at the score CLI, Round 16 measured
  the rules file's line-boundary
  surface, Round 15 the tape file's
  value-shape surface, Round 14 the
  tape file's byte surface, and Round
  13 the rules file's byte surface.
  Its novelty stands scoped against
  its standing neighbours by name:
  UH-22 contracts the rules decode
  discipline itself, that the rules
  file decodes as utf-8-sig and a read
  or decode failure is the named
  cannot-read refusal, and UH-5 the
  inventory discipline at the shared
  synthetic fixture, which carries
  none of these constructions. Both
  rules readers state the same
  inventory law, and the twins agreed
  in every cell: exit, stderr, the
  input tree untouched, and the
  document byte for byte once the
  port's version line is stripped. A
  rule spelled with a checkbox, every
  marker spelled as a numbered marker,
  the markers spelled as asterisks and
  plus signs, a fenced block holding a
  bullet line, a comment block holding
  a bullet line, and the heading
  spelled as a setext heading each
  reproduce the control's document
  byte for byte on both arms, the tape
  read and scored once, six scores and
  one observation. A repeated rule
  adds exactly one key, a duplicates
  array holding the one repeated text;
  an unclosed fence adds exactly one
  key, a warnings array holding the
  one warning that names its opening
  line at line 9 and states the rest
  of the file was read as code. The
  family ran in stdout mode only and
  never named an output, so it does
  not touch the resolver walk. No
  conviction; nothing is repaired.
- UH-107. UH-73's text does not spell
  its output construction; this round's
  measurement family does not touch the
  resolver walk, so the observation is
  carried by name again: the
  head-spelling posture (a head spelling
  replaces the chain's head link itself
  and lands at exit 0 on both sides; a
  through-chain spelling refuses at the
  write; the guard resolves through 990
  splices and fails at the 991st under
  every construction) stands on the
  Round 11 reviews' reproduction,
  uncontracted by any item, and is owed
  to the next round whose family touches
  the walk.
- UH-108. README records 17 of 100
  only in the closure commit. The
  closure commit is written before
  this round's three reviews, in the
  standing form of UH-69, UH-77, UH-82,
  UH-87, UH-92, UH-97, and UH-102, and
  the record takes effect only when the
  owner merges after the reviews,
  fixes, and owner verification.

## Round 18. The read-back, the standing regression, and the rules file's block-closure surface (UH-109 to UH-113)

- UH-109. The owed read-back of PR 24's
  record, read back whole through the
  API. PR 24 stands merged at 3d5b3431,
  its single parent 042d4b29, the merge
  tree 33cebe0c identical to the
  reviewed closure head tree, and the
  README on main recording 17 of 100.
  The body stands in its final form at
  17,961 characters, the lane body at
  12,865 characters, the owner
  completion record appended to it
  (5,096 characters with its leading
  blank lines) with the three reviews
  APPROVE on every axis (spec three
  record-only Minors, standards one
  record-only Minor, red team no
  findings against the slice, one
  record-only Minor shared with
  standards, and one explicit
  limitation, Round 17's red team's own
  builds never running in its sitting,
  charged with no new carry because the
  unbuilt code is byte-identical to the
  landed Round 16 tree's code and
  UH-104 built that code fresh in Round
  17). The census at this read-back:
  four issue comments, zero reviews,
  zero review comments. Three comments
  stood at the owner record (the Trunk
  merged note, the summary shell, and
  the lane's merge request); the fourth
  is the owner's landing comment
  7062504747 itself, posted after the
  merge, and no CodeRabbit comment was
  posted after the landing, so nothing
  post-landing stands to disposition
  beyond the charges themselves. The
  shell 7061695722 in its true final
  form at this read-back is 11,652
  characters, last edited
  2026-11-21T11:13:34Z, its change
  assessment naming the closure head
  8a53dde9, pre-merge checks at 4
  passed and none failed, Merge Risk
  at Minimal, Run ID
  9c7acee2-ed73-4143-b40c-2188a8c6c38e,
  and the sentence that no actionable
  comments were generated in the recent
  review. The build lane first recorded
  the shell at 11,650 characters in the
  body at its earlier edited stamp; the
  owner record states it at 11,652
  characters, two characters longer,
  with every disposition-bearing
  element unchanged, and this read-back
  confirms 11,652 as its true final
  form. Its one style observation, the
  title long at 140 characters with the
  verdict Passed, stands recorded in
  the body. There is nothing to fix and
  nothing to dismiss, and the absence
  is the disposition. This entry also
  contracts Round 16's red team
  limitation in full by name, as the
  owner record charges: the Round 16
  red team's own builds never ran in
  its sitting (the write wave stood
  closed for its whole sitting, its
  probes standing at zero bytes through
  46 probe cycles), its ready runner
  was stopped when its report finalized
  so nothing raced it, and the
  independent-build confirmation that
  stood for five consecutive rounds was
  not counted for Round 16 and stood
  carried until UH-104 discharged it in
  Round 17. The CONTRACT's UH-104 entry
  omitted the runner-stopped clause;
  this entry carries the limitation
  whole, that clause included.
- UH-110. The standing regression, in
  the contracted forms, measured at the
  base (the Round 17 merge 3d5b3431,
  its tree verified blob for blob
  against the API tree before any cell
  was trusted). The oracle pairing
  stands as UH-65 verifies it: the
  archive of the Python final commit
  03658d9, tree ffa48f27, verified blob
  for blob against the driven copy at
  this round's hand, and its own suite
  passing 28. The gate at the base and
  again on this round's final tree:
  cargo test 33 passed and 0 failed (4
  unit, 24 scoring, 5 shapes), clippy
  with warnings denied clean, fmt
  clean, from untruncated captures at
  both trees, and the two builds
  byte-identical at sha256 8ed5606c and
  1,579,944 bytes. battery10 passes
  whole: ALL PASS, the realistic corpus
  at 235 rules, 24 tapes, 5,276
  events, and 42,941 observations over
  an 8,181,065-byte document.
  battery11 stands at its settled
  posture: 18 PASS, and exactly the two
  settled cells X989 and X990 failing
  against the Round 11 instrument's
  refusal expectation while both arms
  land the write by head-link
  replacement at exit 0, read as the
  settled mis-specification from PR
  13's landing, not a conviction;
  X991 and X992 stand in the crash
  class and the sequential-splice cell
  stands as contracted. battery12
  stands whole at UH-79's dispositions
  as contracted in UH-83: eighteen PASS
  lines, FAILURES: 0. battery13 stands
  whole at UH-85's dispositions: R1 to
  R8 all PASS with the variants-equal-
  control cross-check, FAILURES: 0.
  battery14 stands whole at UH-90's
  dispositions: T1 to T8 all PASS with
  both cross-checks, FAILURES: 0.
  battery15 stands whole at UH-95's
  dispositions: V1 to V9 all PASS with
  both cross-checks, FAILURES: 0.
  battery16 stands whole at UH-100's
  dispositions: L1 to L9 all PASS with
  both cross-checks, FAILURES: 0.
  battery17 stands whole at UH-106's
  dispositions: K1 to K9 all PASS with
  both cross-checks, FAILURES: 0, the
  six alternate constructions
  reproducing the control byte for
  byte, the duplicate rule adding
  exactly the duplicates key, and the
  unclosed fence adding exactly the
  warnings key naming line 9. The
  differential harness stands at 15
  cases and 134 steps, running clean
  against this round's builds (0
  failures at the base build and again
  at the head build, exit 0 both
  times), the harness file unmodified
  at sha256 110042d6, and is unchanged
  this round: no case convicted, so no
  case was added. The Quickstart
  capture reproduces the README's
  first-screen document byte for byte
  at 1,687 bytes, exit 0, at both
  trees, from the synthetic rules
  against the synthetic tape.
- UH-111. The rules file's
  block-closure surface, measured fresh
  against the Python oracle, a surface
  no earlier item contracts in its
  scoped form: the contract holds no
  count for a tilde fence, a fence
  closed by a longer run of its own
  character, a fence whose closing run
  is too short, a fence addressed by
  the other character, a fence with an
  info string, an indented fence, a
  comment that opens and closes on one
  line, or a comment block that never
  closes, at the score CLI. Round 17
  measured the rules file's structural
  surface, Round 16 its line-boundary
  surface, Round 15 the tape file's
  value-shape surface, Round 14 the
  tape file's byte surface, and Round
  13 the rules file's byte surface.
  Its novelty stands scoped against
  its standing neighbours by name:
  UH-106 contracts the three block
  constructions of one fenced block
  closed by its own three backticks,
  one comment block closed on its own
  line, and one unclosed backtick
  fence. Both rules readers state the
  same closure law, and the twins
  agreed in every cell: exit, stderr,
  the input tree untouched, and the
  document byte for byte once the
  port's version line is stripped. A
  tilde fence block holding a bullet
  line, a backtick fence closed by a
  longer run, a fence opened with an
  info string, a comment that opens and
  closes on one line holding a bullet
  line, and an indented fence block
  each reproduce the control's document
  byte for byte on both arms, the tape
  read and scored once, six scores and
  one observation. A fence addressed by
  a run of the other character and a
  fence whose closing run is too short
  each add exactly one key, a warnings
  array holding the one warning that
  names the fence's opening line at
  line 9 and states the rest of the
  file was read as code. A comment
  block that never closes adds no key
  at all and reproduces the control
  byte for byte, where an unclosed
  fence warns. The family ran in stdout
  mode only and never named an output,
  so it does not touch the resolver
  walk. No conviction; nothing is
  repaired.
- UH-112. UH-73's text does not spell
  its output construction; this round's
  measurement family does not touch the
  resolver walk, so the observation is
  carried by name again: the
  head-spelling posture (a head spelling
  replaces the chain's head link itself
  and lands at exit 0 on both sides; a
  through-chain spelling refuses at the
  write; the guard resolves through 990
  splices and fails at the 991st under
  every construction) stands on the
  Round 11 reviews' reproduction,
  uncontracted by any item, and is owed
  to the next round whose family touches
  the walk.
- UH-113. README records 18 of 100
  only in the closure commit. The
  closure commit is written before
  this round's three reviews, in the
  standing form of UH-69, UH-77, UH-82,
  UH-87, UH-92, UH-97, UH-102, and
  UH-108, and the record takes effect
  only when the owner merges after the
  reviews, fixes, and owner verification.

## Round 19. The read-back, the standing regression, the gate, and the named-output surface (UH-114 to UH-119)

- UH-114. The owed read-back of PR 26's
  record, read back whole through the
  API. PR 26 stands merged at 53cf2fcd,
  its single parent 3d5b3431, the merge
  tree c07a5f60 identical to the
  reviewed head tree, and the README on
  main recording 18 of 100 in the
  closure commit only. Its chain stands
  at slice b778eff3 carrying CONTRACT.md
  alone (UH-109 to UH-113) and closure
  5bd51b89 carrying README.md alone, the
  head 5bd51b89 at tree c07a5f60. The
  body stands in its final form at
  12,471 characters, the lane's hand-off
  body with no owner completion record
  appended to it, and the census at this
  read-back is three issue comments,
  zero reviews, and zero review
  comments: the Trunk merged note
  7066362594 at 113 characters, the
  CodeRabbit shell 7066364794, and the
  lane's merge comment 7066434975 at 12
  characters. No landing comment stands
  among them, so no corrections stand
  charged to Round 19 from PR 26's
  record, and the absence is the
  disposition. This entry carries PR
  26's final head step 0 account in the
  remedy's form: the closure head
  5bd51b89 is the final head, and the
  shell 7066364794 stands at that head
  in its settled live form at 10,996
  characters (11,009 UTF-8 bytes), last
  edited 2026-11-21T17:23:00Z, Run ID
  93579fc1-d302-4b05-845e-468ce8f187ed,
  its change assessment naming 5bd51b89,
  the sentence that no actionable
  comments were generated in the recent
  review, four pre-merge checks passed
  and none failed, and Merge Risk
  Minimal. The lane's body cited the
  shell at 10,994 characters (11,007
  bytes) at its earlier edited stamp of
  2026-11-21T17:19:41Z; the live form
  stands two characters longer with
  every disposition-bearing element
  unchanged, and this read-back confirms
  10,996 as its settled form. The hosted
  checks on 5bd51b89 at this hand stand
  at the gate check completed success
  twice, the CodeRabbit check completed
  success, and the Trunk Merge Queue
  (main) check completed success.
  Standing on main above the merge is
  the storefront item 3 slice, PR 28,
  merged as squash 627b10b6 with single
  parent 53cf2fcd at tree 9057710c,
  adding the Cargo.toml description
  field; it is no round's work and moves
  no counter. Item 3 at this hand stands
  PASSING on its byte-identity limb,
  verified in its three homes at this
  round's own hand: the repository
  description, README line 3, and the
  Cargo.toml description field
  byte-identical at 169 characters each,
  the field PR 28 added standing where
  Round 18 recorded it absent. UH-54,
  the description's bluepencil-verbs
  clause, stands open as David's call
  and is carried by name in UH-119, not
  repaired.

- UH-115. The standing regression, in
  the contracted forms, measured at the
  base (main 627b10b6, its tree 9057710c
  fetched blob by blob through the API
  and verified blob for blob against the
  API tree before any cell was trusted,
  31 blobs with every git id verified).
  The oracle pairing stands as UH-65
  verifies it: the archive of the Python
  final commit 03658d9, tree ffa48f27,
  verified blob for blob against the
  driven copy at this round's hand (22
  blobs, no mismatches), and its own
  suite passing 28. battery10 passes
  whole: ALL PASS, the realistic corpus
  at 235 rules, 24 tapes, 5,276 events,
  and 42,941 observations over an
  8,181,065-byte document. battery11
  stands at its settled posture: 18
  PASS, and exactly the two settled
  cells X989 and X990 failing against
  the Round 11 instrument's refusal
  expectation while both arms land the
  write by head-link replacement at exit
  0, read as the settled
  mis-specification from PR 13's
  landing, not a conviction; X991 and
  X992 stand in the crash class, the
  sequential-splice cell stands as
  contracted, and the entropy cells E1
  to E5 and the joint cells J1 and J2
  pass. battery12 stands whole at
  UH-79's dispositions as contracted in
  UH-83: eighteen PASS lines, FAILURES:
  0. battery13 stands whole at UH-85's
  dispositions: R1 to R8 all PASS with
  the variants-equal-control
  cross-check, FAILURES: 0. battery14
  stands whole at UH-90's dispositions:
  T1 to T8 all PASS with both
  cross-checks, FAILURES: 0. battery15
  stands whole at UH-95's dispositions:
  V1 to V9 all PASS with both
  cross-checks, FAILURES: 0. battery16
  stands whole at UH-100's dispositions:
  L1 to L9 all PASS with both
  cross-checks, FAILURES: 0. battery17
  stands whole at UH-106's dispositions:
  K1 to K9 all PASS with both
  cross-checks, FAILURES: 0. battery18
  stands whole at UH-111's dispositions:
  M1 to M9 all PASS with both
  cross-checks, FAILURES: 0. The
  differential harness stands at 15
  cases and 134 steps, running clean
  against the base build (0 failures,
  exit 0), the harness file unmodified
  at sha256 110042d6 with its hash
  banked before and after the run, and
  is unchanged this round: no case
  convicted, so no case was added; its
  run against the head build stands in
  UH-116. One instrument note stands
  recorded here: battery11's J1 cell
  imports a module, battery10_copy, that
  stood in the Round 12 to Round 17
  scratches but not in Round 18's or
  this one, and battery11's first three
  tries failed on that import before any
  cell ran; the module is byte-identical
  to the battery10 instrument of its
  era, and the copy standing in this
  round's scratch is this round's
  battery10.py itself, differing from
  Round 18's instrument only in its PORT
  line, which now reads the round's own
  port path from the environment. The
  oracle suite's first tries failed in
  one second each on this box's Python
  path, no figure resting on them; the
  suite as banked ran with the user
  site-packages named on PYTHONPATH and
  passed 28 whole, the environment event
  stated in the body.

- UH-116. The gate. This round's full
  local gates ran in a GitHub codespace
  under the rotation rule (David's
  order, adopted 2026-11-30), not on
  this box: unheard-build, codespace
  unheard-build-gpwpqq576j7fwwg4,
  created at 2026-11-30T18:58:22Z on the
  first attempt, standardLinux32gb at 4
  cores and 15 GB, and stopped the
  moment the last gate finished. The
  repo carries no rust-toolchain.toml;
  rustup stood installed in the
  codespace with --default-toolchain
  none and toolchain 1.91.1 set as its
  default, matching this box's cargo
  1.91.1 and rustc 1.91.1 exactly. The
  codespace's clone stands at 627b10b6
  with its CONTRACT.md and Cargo.toml
  sha256 identical to this round's
  verified base extraction, and cargo
  fetch exited 0 before the first gate.
  Transfers between this box and the
  codespace rode the ssh connection's
  stdin, gh codespace cp having failed
  over scp, each transfer verified by
  sha256 or size at both ends (the gate
  script at 796 bytes under sha256
  5a6ca60f). The base gate ran whole at
  the codespace's first launch (instant
  2026-11-30T19:03:56Z on
  csbase19_launch1_instant.txt, the
  launch's output on
  csbase19_launch1_driver.log): the gate
  log copied back at
  logs/gate-base19.log reads gate start
  2026-11-30T19:04:07Z, cargo test 33
  passed and 0 failed (4 unit, 24
  scoring, 5 shapes) with TEST_EXIT 0,
  clippy with warnings denied at
  CLIPPY_EXIT 0, fmt at FMT_EXIT 0, and
  gate end 2026-11-30T19:04:12Z, the
  base binary at sha256 cb79276e and
  1,577,688 bytes, copied back to this
  round's scratch and verified
  byte-equal there. The binary figure
  moves from Round 18's local figure
  (sha256 8ed5606c at 1,579,944 bytes)
  because the build machine changed to
  the codespace; the head build in the
  same codespace is the comparison that
  binds, and the two stand compared
  below. The head gate ran whole at the
  codespace's first launch on the staged
  closure tree (instant
  2026-11-30T19:37:52Z on
  cshead19_launch1_instant.txt, the
  launch's output on
  cshead19_launch1_driver.log; the tree
  rode the ssh connection into the
  codespace and stood verified there by
  sha256 on its CONTRACT.md and
  README.md against the staged tree, 31
  files): the gate log copied back at
  logs/gate-head19.log reads gate start
  2026-11-30T19:38:45Z, the same 33
  tests passing (4 unit, 24 scoring, 5
  shapes) with TEST_EXIT 0, CLIPPY_EXIT
  0, and FMT_EXIT 0, and gate end
  2026-11-30T19:38:50Z, the head binary
  at sha256 cb79276e and 1,577,688
  bytes, byte-identical to the base
  binary, copied back to this round's
  scratch and verified byte-equal there.
  A service restart crossed this lane's
  first polling call after the launch;
  the gate stood complete inside the
  codespace at the first poll afterward,
  its log whole, and no figure rests on
  the interrupted call. The codespace's
  stop issued the moment this gate
  finished, the machine reading
  ShuttingDown as it went, its storage,
  toolchain, and target cache standing
  for the next round. The closure tree
  gated here differs from the pushed
  closure tree only in this item's own
  head-gate paragraph, completed after
  the gate; every code file stands
  blob-identical between the gated tree
  and the pushed tree. The differential
  ran against the head build at 15
  cases, 134 steps, and 0 failures, exit
  0, and the Quickstart capture
  reproduced the README's first-screen
  document byte for byte at 1,687 bytes,
  exit 0, at both trees, from the
  synthetic rules against the synthetic
  tape. The gate banks this item's
  account covers stand as follows, its
  list scoped to the codespace, gate,
  differential, and Quickstart chains
  this item states:
  cs_create19_instant.txt,
  cs_create19.log,
  csbase19_launch1_instant.txt,
  csbase19_launch1_driver.log,
  logs/gate-base19.log,
  cshead19_launch1_instant.txt,
  cshead19_launch1_driver.log,
  logs/gate-head19.log,
  logs/differential.log,
  logs/differential-head.log,
  logs/harness-hash-before.txt,
  logs/harness-hash-after.txt, and
  logs/quickstart.log; the battery and
  suite banks stand named in UH-115 and
  UH-117.

- UH-117. The named-output surface in
  plain constructions, measured fresh
  against the Python oracle, a surface
  no earlier item contracts in its
  scoped form: every prior measurement
  family (Rounds 13 to 18) ran in stdout
  mode only and never named an output,
  so the score CLI's -o and --output
  path stands unmeasured outside the
  resolver walk's spelled constructions
  of UH-73 and battery11. Its novelty
  stands scoped against its standing
  neighbours by name: UH-73 contracts
  the splice boundary for a spelled
  output chain, battery11 cells the
  walk's guard at its settled postures,
  and UH-74 contracts the entropy read's
  semantics for one file-mode write; no
  item contracts a plainly spelled
  output's landing, overwrite,
  subdirectory, missing-directory,
  input-guard, or repeated-flag
  postures. The fixed inputs are the
  synthetic rules file and the synthetic
  tape alone, so the control document is
  the Quickstart document; each arm ran
  in its own identical cell directory,
  and no symlink stands anywhere in any
  cell's paths. The twins agreed in
  every cell under the family's
  normalization, stated once here: exit
  and stderr stand byte for byte raw in
  every cell, and stdout stands byte for
  byte raw in every twin cell, empty on
  both arms in the landing and refusal
  cells alike; the control cell's
  documents, the named file's bytes, and
  the resulting trees stand compared
  once the port's version line is
  stripped, the trees with that line
  stripped from the port's document
  files, under the standing twin
  convention of UH-110. W1's counts
  under that normalization stand at
  1,654 bytes for the stripped document
  on both arms, the oracle's raw
  document at 1,654 bytes and the port's
  raw document at 1,687 bytes, the
  difference exactly the 33-byte version
  line. The family stands at 11 of 11
  cells at its first gated run with
  FAILURES: 0 and both cross-checks
  passing. W1, the control in stdout
  mode, stands at the Quickstart
  document (1,654 bytes on the oracle,
  1,687 on the port with its version
  line). The landing cells agree whole:
  W2 (-o out.json), W3 (--output
  out.json), W4 (--output=out.json, the
  equals spelling admitted on both
  arms), W5 (-o over an existing file
  holding junk bytes, overwritten), W6
  (-o sub/out.json with sub standing),
  and W10 (-o first.json -o second.json,
  the last spelling winning on both
  arms, second.json landed and
  first.json absent) each land the
  control document at exit 0 with empty
  stdout and empty stderr. W7 (-o
  missing/out.json, the parent directory
  absent) refuses at exit 1 on both arms
  with the line "error, cannot write the
  observations file, missing/out.json",
  nothing landed and the tree untouched.
  The input-guard cells refuse at exit 1
  on both arms with the line "error,
  unheard never writes to its inputs",
  nothing landed and the tree untouched:
  W8 (-o naming the tapes directory), W9
  (-o naming the rules file itself, its
  176 shipped bytes standing after the
  refusal), and W11 (-o naming a tape
  file). The landed-equal-control
  cross-check holds for every landing
  cell, and the repeated-flag
  cross-check holds first.json absent on
  both arms. The family named outputs
  only in plain constructions and celled
  no symlink spelling, so it does not
  contract the resolver walk's spelled
  constructions; UH-118 carries that
  observation by name. No conviction;
  nothing is repaired. The postures in
  this item stand scoped to the
  surface's cell selection.

- UH-118. UH-73's text does not spell
  its output construction; this round's
  measurement family names outputs only
  in plain constructions and cells no
  symlink spelling, so the observation
  is carried by name again: the
  head-spelling posture (a head spelling
  replaces the chain's head link itself
  and lands at exit 0 on both sides; a
  through-chain spelling refuses at the
  write; the guard resolves through 990
  splices and fails at the 991st under
  every construction) stands on the
  Round 11 reviews' reproduction,
  uncontracted by any item, and is owed
  to the next round whose family touches
  the walk.

- UH-119. Closure. The rounds ledger
  line stands removed from the README in
  the closure commit under the fleet
  ruling of 2026-11-30: rounds ledger
  lines move out of READMEs fleet-wide,
  counters living in the records
  instead, and this CONTRACT item is the
  record that carries the count, 19 of
  100. The closure commit is written
  before this round's three reviews, in
  the standing form of UH-69, UH-77,
  UH-82, UH-87, UH-92, UH-97, UH-102,
  UH-108, and UH-113, and the record
  takes effect only when the owner
  merges after the reviews, fixes, and
  owner verification. Item 3 stands
  PASSING on its byte-identity limb in
  its three homes at 169 characters,
  verified in UH-114 and not repaired;
  UH-54 stands open as David's call,
  carried by name as it stands. Step 0
  at the closure head e3544cbb stands as
  follows in full. The CodeRabbit shell
  7290149495 stands banked whole at two
  polls under distinct filenames: its
  in-progress form at the first poll
  (5,202 characters, 5,204 UTF-8 bytes,
  created 2026-11-30T19:55:49Z, Run ID
  b07f4398-c19a-4bd1-b7c6-404bd346cab2)
  and its settled form at the second
  (9,083 characters, 9,095 UTF-8 bytes,
  last edited 2026-11-30T19:58:11Z), its
  change assessment naming e3544cbb,
  four pre-merge checks passed and none
  failed, and Merge Risk Low. Its review
  6119528521 stands COMMENTED with
  exactly one actionable comment,
  4744700696 on this CONTRACT (Minor,
  Functional Correctness), against
  UH-117's agreement sentence, which had
  attached the version-line stripping to
  the named file alone while the
  family's instrument also compares the
  control cell's documents and the
  resulting trees under that stripping.
  The comment stands valid in substance
  and is repaired in the completion
  commit, confined to UH-117's agreement
  sentence, which now states the
  normalization's scope as the
  instrument applies it, with W1's raw
  and stripped counts side by side; the
  comment's own suggested wording was
  not adopted where it misstated the
  instrument, whose control-cell
  comparison strips the line rather than
  comparing raw. CodeRabbit appended its
  release-notes block (## Summary by
  CodeRabbit) to the end of the PR body,
  after the Review readiness block, the
  append standing at 641 characters in
  the body as read back whole at the
  final hand and banked at
  body31_live_at_final_hand.md in the
  lane's scratch; this item's earlier
  form stated no such edit, and the
  correction rides in a further commit
  confined to this sentence, with the
  append and the correction stated in
  the body's Step 0 section, whose final
  form removes the appended block. No
  other review comment stands at the
  closure head. The hosted checks on
  e3544cbb at the settling poll stand
  completed success whole: the gate
  check twice, CodeRabbit, CodeQL, and
  Analyze (actions), Analyze (python),
  and Analyze (rust). The census at the
  closure head stands at three issue
  comments (the Trunk note 7290145516 at
  403 characters, the shell 7290149495,
  and this round's merge comment
  7290369077 at 12 characters, posted
  2026-11-30T20:04:35Z), one review, and
  one review comment. This completion
  commit's scope stands confined to this
  item's account and the UH-117 repair
  it records, CONTRACT.md alone. This
  item's account of step 0 stands scoped
  to the closure head in this form; the
  final head's step 0 account rides into
  Round 20's read-back item in the
  remedy's form.

## Round 20. The read-back, the standing regression, the gate, and the spelled-output surface (UH-120 to UH-125)

- UH-120. The owed read-back of PR 31's
  record, read back whole through the
  API, its owner completion record and
  landing comment included, and of PR 33
  whole. PR 31 stands merged at
  c8cbb691, its single parent 627b10b6,
  the merge tree a546db96 identical to
  the completion head tree, and the
  README on main carrying no rounds
  ledger line, the count standing in
  UH-119. Its chain stands at slice
  36c66ea6 carrying CONTRACT.md alone
  (UH-114 to UH-118), closure e3544cbb
  carrying CONTRACT.md and README.md,
  and completion af48e9a4 carrying
  CONTRACT.md alone, the head af48e9a4
  at tree a546db96; the correction
  2ae0a3f8, carrying CONTRACT.md alone
  and confined to UH-119's body-edit
  sentence, stands pushed on
  refine/uh-round19 and never landed as
  itself. The body stands in its final
  form at 15,162 characters, the lane's
  hand-off body at 11,763 characters
  with the owner completion record
  appended to it, and the census at this
  read-back is four issue comments, one
  review, and one review comment: the
  Trunk merged note 7290145516 at 113
  characters in its settled form (at the
  closure census it stood at 403
  characters in its waiting form), the
  CodeRabbit shell 7290149495, the
  lane's merge comment 7290369077 at 12
  characters, posted
  2026-11-30T20:04:35Z, and the owner's
  landing comment 7291550332 at 3,073
  characters, which charges this round;
  every censused comment's text stands
  banked whole in this round's scratch.
  The review 6119528521 stands COMMENTED
  with exactly one review comment,
  4744700696 at 2,451 characters on this
  CONTRACT, repaired in the completion
  commit confined to UH-117's agreement
  sentence. This entry carries PR 31's
  final head step 0 account in the
  remedy's form: the final head is the
  correction head 2ae0a3f8, and UH-119's
  account stands scoped to the closure
  head. At the completion head af48e9a4
  the shell 7290149495 stands
  re-rendered under Run ID
  670957ab-0453-4708-b151-ff33a2ebabc4
  at 11,785 characters (11,799 UTF-8
  bytes), last edited
  2026-11-30T20:10:00Z, reviewing the
  completion diff e3544cbb to af48e9a4,
  four pre-merge checks passed and none
  failed, and Merge Risk Low, banked
  whole at two polls under distinct
  filenames, no new review or review
  comment posted, and the repaired
  comment standing outdated at 2,451
  characters; the hosted checks on
  af48e9a4 stand completed whole, the
  gate check success twice, Analyze
  (actions), Analyze (python), and
  Analyze (rust) success, CodeQL
  success, and CodeRabbit neutral. At
  the correction head 2ae0a3f8 the shell
  stands unre-rendered in its af48e9a4
  form across three further polls, each
  banked whole under its own filename,
  no new review or review comment
  stands, and the gate check stands
  completed success (the ci run of
  2026-11-30T20:20:13Z); at this
  read-back's hand the shell stands live
  at 11,785 characters, last edited
  2026-11-30T20:10:00Z, unchanged from
  the correction polls. The charges the
  landing comment lays on this round
  stand discharged as follows, each in
  its line. The append: CodeRabbit
  appended its release-notes block (##
  Summary by CodeRabbit) to the end of
  PR 31's body, after the Review
  readiness block, the append standing
  at 641 characters in the body as read
  back whole at the final hand and
  banked in the Round 19 scratch. The
  false sentence and its cure: UH-119 as
  landed stated that CodeRabbit made no
  edit to the PR body's text at the
  closure head, which was false; the
  correction commit 2ae0a3f8 replaced
  that sentence, confined to it, but
  never landed, and the owner carried
  the identical corrected sentence onto
  main as PR 33 (branch
  docs/uh119-correction, head 79713cf8,
  CONTRACT.md alone at 17 additions and
  4 deletions), which stands merged at
  8bae8d15, its single parent c8cbb691,
  so the CONTRACT on main carries the
  true account and the false sentence
  stands nowhere on main. The
  queue-merge event: the Trunk queue
  merged the validated completion head
  af48e9a4 while the branch ref already
  stood at the correction commit
  2ae0a3f8, which is why the correction
  never landed as itself. The landed
  body's misstatements, stated by name
  so the body's account stands corrected
  in the record: its Summary counts the
  chain at four commits (slice, closure,
  completion, and correction) and its
  What lands list names the correction
  as landing, where the landed chain is
  three, the correction never having
  landed as itself; and its Review
  readiness block names 2ae0a3f8 as the
  reviewed head (Reviewed head SHA
  2ae0a3f83bd4988d42b8669b1d3aee961d6ba312)
  while the tree that landed is
  af48e9a4's; every figure in the body
  traces to the landed head's banks, the
  misstatements are confined to the
  chain's naming, and the owner
  completion record appended to the body
  corrects both points. PR 33's own
  record stands read whole: its body at
  1,373 characters, its census at three
  issue comments (the Trunk note
  7291204996 at 113 characters, the
  owner's merge comment 7291205157 at 12
  characters, and the CodeRabbit shell
  7291206824 at 4,736 characters, each
  banked whole in this round's scratch),
  zero reviews, and zero review
  comments; its shell stands in its
  rate-limited form, no review run, so
  no finding stands on PR 33 to
  disposition. Item 3 at this hand
  stands PASSING on its byte-identity
  limb, verified in its three homes at
  this round's own hand: the repository
  description, README line 3, and the
  Cargo.toml description field
  byte-identical at 169 characters each.
  UH-54, the description's
  bluepencil-verbs clause, stands open
  as David's call and is carried by name
  in UH-125, not repaired.

- UH-121. The standing regression, in
  the contracted forms, measured at the
  base (main 8bae8d15, its tree 586a9efb
  fetched blob by blob through the API
  and verified blob for blob against the
  API tree before any cell was trusted,
  31 blobs with every git id verified;
  the pairing re-verified at the
  completion lane's hand,
  pairing20.log). The oracle pairing
  stands as UH-65 verifies it: the
  archive of the Python final commit
  03658d9, tree ffa48f27, verified blob
  for blob against the driven copy at
  this round's hand (22 blobs, no
  mismatches), and its own suite passing
  28. battery10 passes whole: ALL PASS,
  the realistic corpus at 235 rules, 24
  tapes, 5,276 events, and 42,941
  observations over an 8,181,065-byte
  document. battery11 stands at its
  settled posture: 18 PASS, and exactly
  the two settled cells X989 and X990
  failing against the Round 11
  instrument's refusal expectation while
  both arms land the write by head-link
  replacement at exit 0, read as the
  settled mis-specification from PR 13's
  landing, not a conviction; X991 and
  X992 stand in the crash class, the
  sequential-splice cell stands as
  contracted, and the entropy cells E1
  to E5 and the joint cells J1 and J2
  pass. battery12 stands whole at
  UH-83's contracted dispositions:
  eighteen PASS lines, FAILURES: 0.
  battery13 stands whole at UH-85's
  dispositions: R1 to R8 all PASS with
  the variants-equal-control
  cross-check, FAILURES: 0. battery14
  stands whole at UH-90's dispositions:
  T1 to T8 all PASS with both
  cross-checks, FAILURES: 0. battery15
  stands whole at UH-95's dispositions:
  V1 to V9 all PASS with both
  cross-checks, FAILURES: 0. battery16
  stands whole at UH-100's dispositions:
  L1 to L9 all PASS with both
  cross-checks, FAILURES: 0. battery17
  stands whole at UH-106's dispositions:
  K1 to K9 all PASS with both
  cross-checks, FAILURES: 0. battery18
  stands whole at UH-111's dispositions:
  M1 to M9 all PASS with both
  cross-checks, FAILURES: 0. battery19
  stands whole at UH-117's dispositions:
  W1 to W11 all PASS with both
  cross-checks, FAILURES: 0. The
  differential harness stands at 15
  cases and 134 steps, running clean
  against the base build (0 failures,
  exit 0), the harness file unmodified
  at sha256 110042d6 with its hash
  banked before and after the run, and
  is unchanged this round: no case
  convicted, so no case was added; its
  run against the head build stands in
  UH-122. The units stand banked under
  their own logs with the runner's
  accounting in logs/exits-split20.txt:
  the original lane banked batteries 12
  to 16 at try 1 before standing silent,
  and the completion lane banked the
  rest, batteries 17, 18, 19, 10, and 11
  each at try 1. Two environmental
  events stand recorded here. The
  differential's first run died in
  fixture construction on this box's
  disk quota (Errno 122) at the
  990-splice case's chain building,
  under concurrent battery runs, its
  partial log banked at
  differential_base_tmp.log; the run
  banked whole here ran alone after the
  spent battery work directories were
  cleaned from this scratch, its log at
  logs/differential.log. The oracle
  suite's runner tries failed in seconds
  each on this box's Python path (no
  module named pytest for the root exec
  user), no figure resting on them; the
  suite as banked ran by hand with the
  user site-packages directory named on
  PYTHONPATH and passed 28 whole, the
  hand run noted in the exits file, on
  Round 19's pattern. battery11's single
  try ran about five minutes under the
  volume's quota pressure and banked
  whole at the settled posture.

- UH-122. The gate. This round's base
  gate ran whole in a GitHub codespace
  under the rotation rule (David's
  order, adopted 2026-11-30), not on
  this box: unheard-build, codespace
  unheard-build-gpwpqq576j7fwwg4,
  created in Round 19 and stopped since,
  its toolchain standing from Round 19
  (rustup with --default-toolchain none
  and toolchain 1.91.1 set as its
  default; the repo carries no
  rust-toolchain.toml). The start stood
  refused at attempts 1 to 9 on the
  fleet two-machine cap, each attempt
  banked in cs_start20_attempts.log, and
  started at attempt 10 (CS_OK at
  2026-11-30T21:32:36Z, the machine
  standing started at
  2026-11-30T21:33:02Z). The base gate
  ran whole at the codespace's first
  launch (instant 2026-11-30T21:36:57Z
  on csbase20_launch1_instant.txt): the
  gate log copied back at
  logs/gate-base20.log reads gate start
  2026-11-30T21:37:10Z, cargo test 33
  passed and 0 failed (4 unit, 24
  scoring, 5 shapes) with TEST_EXIT 0,
  clippy with warnings denied at
  CLIPPY_EXIT 0, fmt at FMT_EXIT 0, and
  gate end 2026-11-30T21:37:29Z, the
  base binary at sha256 cb79276e and
  1,577,688 bytes, byte-identical to
  Round 19's codespace binary as it
  stands, copied back to this round's
  scratch and verified byte-equal there.
  The head gate stands
  environment-blocked in the codespace:
  codespaces stand blocked account-wide
  on an HTTP 402 billing disallowance,
  the completion lane's own probe
  (instant 2026-12-01T22:33:46Z on
  cs_probe20_completion_instant.txt, its
  output banked at
  cs_probe20_completion.log) reading the
  disallowance in its own words, so no
  codespace start stands available to
  this round's head gate and no figure
  in this round rests on one. The head
  tree's gate ran instead by the local
  build-slot fallback the round's
  charges allow on outright codespace
  failure, stated here, in UH-125, and
  in the body: the closure tree gated
  locally on this box under the
  serialized build slot (flock on the
  lane lock, one heavy build at a time,
  the codespace gate script run against
  the local tree and a per-lane target),
  launch instant 2026-12-01T23:19:49Z on
  gate_head_local_instant.txt, the gate
  log at logs/gate-head20-local.log
  reading gate start
  2026-12-01T23:22:26Z, cargo test 33
  passed and 0 failed (4 unit, 24
  scoring, 5 shapes) with TEST_EXIT 0,
  clippy with warnings denied at
  CLIPPY_EXIT 0, fmt at FMT_EXIT 0, and
  gate end 2026-12-01T23:26:56Z, the
  local head binary at sha256 8ed5606c
  and 1,579,944 bytes, not
  byte-identical to the codespace base
  binary, as a local build stands
  against a codespace build. The closure
  tree gated there differs from the
  completion tree pushed here only in
  CONTRACT.md (this item's own
  final-form account, UH-124's
  guard-limb scoping, and UH-125's full
  account), every code file
  blob-identical between the two trees.
  The differential at the head build
  stands at logs/differential-head.log
  (15 cases, 134 steps, 0 failures, exit
  0, its first two lines reading
  8ed5606c and 8ed5606c, the port path
  restored to the base binary after the
  run), and the Quickstart capture
  stands at 1,687 bytes at both trees,
  byte-identical to the README block and
  to each other, exits 0. The merge
  verdict stands on hosted green on the
  exact head plus the three reviews
  under the fleet's Actions-first rule.
  The gate banks this item's account
  covers stand as follows, its list
  scoped to the codespace start, base
  gate, probe, and fallback chains this
  item states: cs_start20_instant.txt,
  cs_start20_driver.log at zero bytes,
  cs_start20_attempts.log,
  csbase20_launch1_instant.txt,
  logs/gate-base20.log,
  cs_probe20_completion_instant.txt,
  cs_probe20_completion.log,
  gate_head_local_instant.txt,
  logs/gate-head20-local.log, and
  logs/differential-head.log.

- UH-123. The spelled-output surface:
  the score CLI's -o/--output path where
  the spelling itself carries symlinks,
  the resolver walk's spelled
  constructions, measured fresh against
  the Python oracle, a surface no
  earlier item contracts in its scoped
  form: every prior family ran with no
  symlink standing anywhere in any
  cell's paths (battery19's plain
  constructions of UH-117) or celled the
  walk only at battery11's splice
  boundary and guard postures (UH-73's
  nested chains naming the output at 989
  to 992 splices and its sequential
  600+600 spelling). The fixed inputs
  are the synthetic rules file and the
  synthetic tape alone, so the control
  document is the Quickstart document;
  each arm ran in its own identical cell
  directory built by the same builder,
  symlinks standing only where a cell's
  own construction puts them. The twins
  agreed in every cell under the
  family's normalization, stated once
  here: exit code, stderr bytes, and
  stdout bytes compared exactly; the
  named file's bytes and the resulting
  trees compared once the port's version
  line is stripped, the trees with links
  recorded by their targets, so a
  replaced head link shows as exactly
  one changed entry. The family stands
  proposed in the lane record before any
  run, and its cells stand amended on
  the exploratory probes' evidence
  before the gated run, the amendments
  recorded in the lane record: Y4 and Y5
  re-contracted as refusal cells where
  the probes measured refusals, Y9 and
  Y10 contracted as landing cells, and
  Y13 to Y16 added with the through
  boundary pinned exactly. The family
  stands at 16 of 16 cells at its gated
  run with FAILURES: 0 and its
  cross-check passing, the
  landed-equal-control check holding
  over 18 landed documents compared, and
  the one-changed-entry check standing
  built into every landing head cell's
  own assertions. Y1, the control in a
  plain spelling, lands the control
  document at exit 0. The head spellings
  land by head-link replacement at exit
  0, exactly the head entry changed and
  every other link and file standing at
  its seeded bytes: Y2 (one splice to an
  existing plain file), Y3 (two
  splices), Y6 (dangling, its target
  still absent after the landing), and
  Y11 (a chain of 990 splices, the guard
  resolving and the head link replaced).
  Y4 (a head spelling resolving onto the
  rules input) and Y5 (a head spelling
  resolving onto a tape file) refuse at
  exit 1 with the never-writes line on
  both arms, nothing landed and the tree
  untouched: the guard resolves a head
  spelling onto its target and refuses
  where the target is an input, and
  head-link replacement lands only where
  the resolved target is not an input.
  Y12 (a chain of 991 splices) stands in
  the crash class on both arms, the port
  exiting 1 silently and the oracle
  exiting 1 under a RecursionError
  traceback, nothing landed and the tree
  untouched. The through spellings land
  at exit 0 in the real directory: Y7
  (one splice), Y9 (two splices), Y10
  (ten splices), and Y15 (forty
  splices). The through spellings refuse
  at exit 1 with the cannot-write line
  naming the spelled output, nothing
  landed and the tree untouched: Y16
  (forty-one splices), Y13 (one hundred
  splices), and Y14 (six hundred
  splices). The through refusal onsets
  at exactly 41 splices in the directory
  components, the write stage's own
  resolution limit, distinct from the
  guard's 990-splice walk budget of
  UH-73. Y8 (a through spelling into the
  tapes directory) refuses at exit 1
  with the never-writes line on both
  arms, the guard resolving the spelling
  onto a path inside its inputs, nothing
  landed and the tree untouched. The
  gated run stands at try 2 in the
  runner's accounting
  (logs/exits-split20.txt), try 1 having
  failed with its log not preserved
  under the runner's per-try overwrite
  and no figure resting on it; every
  figure in this item traces to the
  banked try 2 log (logs/battery20.log).
  No conviction; nothing is repaired.
  The postures in this item stand scoped
  to the surface's cell selection.

- UH-124. UH-73's head-spelling posture,
  carried by name in UH-112 and UH-118
  as standing on the Round 11 reviews'
  reproduction, uncontracted by any
  item, stands contracted in fact by
  UH-123's cells, each limb named with
  the cells that contract it. The head
  limb (a head spelling replaces the
  chain's head link itself and lands at
  exit 0 on both sides) stands
  contracted by Y2, Y3, Y6, and Y11, and
  refined by Y4 and Y5: replacement
  lands only where the resolved target
  is not an input, and where a head
  spelling resolves onto an input the
  guard refuses at exit 1 with the
  never-writes line, nothing landed. The
  through limb (a through-chain spelling
  refuses at the write) stands
  contracted and refined by Y7, Y9, Y10,
  Y15, Y16, Y13, and Y14: a through
  spelling lands in the real directory
  at one, two, ten, and forty splices,
  and refuses at the write with the
  cannot-write line at forty-one, one
  hundred, and six hundred splices, the
  refusal onsetting at exactly 41
  splices in the directory components,
  the write stage's own resolution
  limit; and by Y8, a through spelling
  resolving onto a path inside the
  inputs refuses with the never-writes
  line instead. The guard limb (the
  guard resolves through 990 splices and
  fails at the 991st under every
  construction, as the posture stands
  carried) stands contracted and refined
  by Y11 (990 splices resolve in a head
  chain, the head link replaced, exit 0)
  and Y12 (the 991st failing in the
  crash class on both arms), beside
  UH-73's own nested-chain cells at the
  same boundary: the 991st failure
  stands measured for nested chains, and
  UH-73's sequential spelling (1,200
  splices in total at no nesting deeper
  than 600) passes the guard, so the
  budget counts nesting depth and not
  splices in total. No limb of the
  carried posture stands left scoped:
  each stands celled in the
  spelled-output constructions of UH-123
  or in UH-73's own cells, and the
  posture stands carried by name no
  longer.

- UH-125. Closure. The rounds ledger
  line stands already removed from the
  README under the fleet ruling of
  2026-11-30, no README change riding
  this round, and this CONTRACT item is
  the record that carries the count, 20
  of 100. The closure commit is written
  before this round's three reviews, in
  the standing form of UH-69, UH-77,
  UH-82, UH-87, UH-92, UH-97, UH-102,
  UH-108, UH-113, and UH-119, and the
  record takes effect only when the
  owner merges after the reviews, fixes,
  and owner verification. Item 3 stands
  PASSING on its byte-identity limb in
  its three homes at 169 characters,
  verified in UH-120 and not repaired;
  UH-54 stands open as David's call,
  carried by name as it stands. Step 0
  at the closure head (PR 35, head
  b3104339) stands as follows, every
  censused comment's text banked whole
  at each poll under per-form filenames
  and a body read banked at every poll.
  The Trunk note stands at 403
  characters in its standing text,
  carrying no queue status at this
  head's polls. The CodeRabbit
  walkthrough stands posted first in its
  review-in-progress form at 5,188
  characters and edited to its final
  form at 8,582 characters. The
  CodeRabbit review stands COMMENTED at
  4,072 characters, carrying two
  actionable comments and no others. The
  first inline comment (1,980
  characters, at UH-122) observes that
  the closure head's UH-122 states its
  fallback account in a completion form
  the head does not contain; it stands
  cured by this completion form itself,
  which carries the fallback gate's run,
  results, and bank paths in full. The
  second inline comment (3,167
  characters, at UH-124) stands valid:
  the guard limb as carried states the
  991st failure under every
  construction, where UH-73 measures
  that failure for nested chains and its
  sequential spelling passes the guard;
  it stands fixed in this completion
  commit, the limb scoped to nested
  chains with the depth point stated. A
  CodeRabbit summary append of 563
  characters stands on the closure
  head's body (the banked body read at
  9,991 characters against the composed
  9,428), and it stands cured by the
  body's re-patch whole at the final
  head. The closure head's hosted checks
  stand green whole: the gate check
  twice, CodeQL, the CodeRabbit check,
  and Analyze for rust, actions, and
  python, each completed at success. The
  round's environmental events stand as
  follows, each in its own clause. A
  service restart crossed the original
  lane's first base-tree extraction, and
  the extraction stands re-run whole and
  verified complete. The original build
  lane stood silent from
  2026-11-30T21:42Z, and a completion
  lane seated by the owner carried the
  round from its banked record, no
  completed work redone. The codespace
  start stood refused at attempts 1 to 9
  on the fleet two-machine cap and
  started at attempt 10, and the base
  gate ran whole at its first launch.
  Codespaces then stood blocked
  account-wide on an HTTP 402 billing
  disallowance, and the completion
  lane's single probe read the
  disallowance in its own words, the
  codespace head gate standing unrun as
  this round's stated limitation. The
  differential's first run died in
  fixture construction on this box's
  disk quota, and its banked runs ran
  alone after the spent battery work
  directories were cleaned from the lane
  scratch. battery20's try 1 failed with
  its log not preserved under the
  runner's per-try overwrite, and the
  family's figures rest on the banked
  try 2 alone. The oracle suite's runner
  tries failed in seconds on this box's
  Python path, and the suite stands
  banked from a hand run with the user
  site-packages directory named on
  PYTHONPATH. battery11's single try ran
  about five minutes under the volume's
  quota pressure and banked whole. The
  head gate ran locally under the
  serialized build slot, its launch
  instant and the gate log's own start
  standing about three minutes apart
  behind another lane's build. The
  round's negatives stand in full: no
  cell of any battery convicted either
  side of anything; no code stands
  repaired; no README change rides this
  round; item 3 stands not repaired, its
  limb passing; UH-54 stands not
  repaired; the codespace head gate
  stands unrun; and no gate ran on the
  slice tree, the fallback having gated
  the closure tree. This item's account
  in this form stands scoped to the
  closure head and to the completion
  commit that carries it; the final
  head's step 0 account rides into Round
  21's read-back item in the remedy's
  form.

## Round 21. The read-back, the standing regression, the gate, the celled walk shapes, and the spelled-input surface (UH-126 to UH-131)

- UH-126. The owed read-back of PR 35's
  record, read back whole through the
  API, its owner completion record and
  landing comment included. PR 35 stands
  merged at e84b4cb7, its single parent
  8bae8d15, the merge tree fbf5cef3
  identical to the completion head tree,
  and the README on main carrying no
  rounds ledger line, the count standing
  in UH-125. Its chain stands at slice
  2f34cbec carrying CONTRACT.md alone
  (UH-120 to UH-124), closure b3104339
  carrying CONTRACT.md alone (UH-125 in
  its closure form), and completion
  9b4c35eb carrying CONTRACT.md alone
  (UH-122 and UH-125 in full, UH-124
  scoped), the head 9b4c35eb at tree
  fbf5cef3. The body stands in its final
  form at 21,193 characters, the lane's
  restored body at 11,513 characters
  with the owner completion record
  appended to it, and the census at this
  read-back is four issue comments, one
  review, and two review comments: the
  Trunk note 7329780664, the CodeRabbit
  shell 7329784560, the lane's merge
  comment 7330093552 at 12 characters,
  posted 2026-12-02T00:03:43Z, and the
  owner's landing comment 7331435891 at
  1,608 characters, posted
  2026-12-02T01:12:29Z, which appends
  the completion record and charges this
  round; every censused comment's text
  stands banked whole in this round's
  scratch at this read-back hand, the
  shell at its live 8,588 characters and
  the Trunk note at its 113 characters
  in merged form included, the forms
  Round 20's scratch left unbanked now
  banked. This entry carries PR 35's
  final head step 0 account in the
  remedy's form: the final head is the
  completion head 9b4c35eb, and UH-125's
  account stands scoped to the closure
  head. At the closure head b3104339 the
  Trunk note stands at 403 characters in
  its standing text, carrying no queue
  status; the shell stands posted first
  in its review-in-progress form at
  5,188 characters with Run ID
  6125176b-95fe-4b62-9fec-c5e8cabb967c
  standing in that form, and edited to
  its final form at 8,582 characters;
  the review 6142303997 stands COMMENTED
  at 4,072 characters carrying Run ID
  6125176b-95fe-4b62-9fec-c5e8cabb967c,
  against the closure head, with exactly
  two review comments, 4762705605 at
  1,980 characters on UH-122 and
  4762705612 at 3,167 characters on
  UH-124; a CodeRabbit summary append of
  563 characters stands on the closure
  head's body (the banked body read at
  9,991 characters against the composed
  9,428), cured by the body's re-patch
  whole at the final head; and the
  hosted checks stand completed whole,
  the gate check success twice, Analyze
  (actions), Analyze (python), and
  Analyze (rust) success, CodeQL
  success, and CodeRabbit neutral. The
  two findings stand dispositioned as
  follows, each in its line. The first
  inline comment (1,980 characters, at
  UH-122) observes that the closure
  head's UH-122 states its fallback
  account in a completion form the head
  does not contain; it stands valid as
  an observation of that head and cured
  by the completion form itself, which
  carries the fallback gate's run,
  results, and bank paths in full, not
  argued on the PR. The second inline
  comment (3,167 characters, at UH-124)
  stands valid: the guard limb as
  carried states the 991st failure under
  every construction, where UH-73
  measures that failure for nested
  chains and its sequential spelling
  passes the guard; it stands fixed in
  the completion commit, the limb scoped
  to nested chains with the depth point
  stated. At the final head 9b4c35eb the
  Trunk note stands at 403 characters at
  every poll; the shell stands edited
  for the new head's cycle at 11,284
  characters at the first and second
  polls, its in-progress form carrying a
  quoted Run ID
  f35d026a-4bcf-4a28-a5df-859537bed018
  with no review standing posted under
  it, and at 8,586 characters at the
  third poll; no new review and no new
  review comment stands; the two review
  comments stand in their edited forms
  at 2,011 and 3,198 characters, each
  carrying CodeRabbit's
  addressed-in-commit marker naming the
  completion commit; the body reads
  stand banked at every poll (9,991
  characters before the re-patch and
  11,513 after it, read back equal); and
  the hosted checks stand completed
  whole at the lane's census of seven
  runs, eight standing at this read-back
  with the Trunk Merge Queue (main) run,
  completed at success, named as the
  eighth. The post-poll forms stand as
  follows at this read-back's hand: the
  shell stands live at 8,588 characters,
  last edited 2026-12-02T00:03:22Z,
  exactly two blank lines added inside
  its change-assessment comment block
  against the third poll's banked form,
  diffed at this round's hand, its
  walkthrough describing the closure
  diff up to b3104 at Merge Risk Low and
  carrying no Run ID line in this form;
  the Trunk note stands live at its 113
  characters in merged form, last edited
  2026-12-02T00:11:03Z. The gate's
  resolution stands in one line with its
  banks: the base gate ran whole in the
  unheard-build codespace before the
  account billing block (Round 20's
  logs/gate-base20.log; the base binary
  at sha256 cb79276e and 1,577,688
  bytes); the codespace head gate never
  ran, blocked on the HTTP 402 billing
  disallowance at the completion lane's
  single banked probe (Round 20's
  cs_probe20_completion.log, 272 bytes,
  its instant 2026-12-01T22:33:46Z); the
  head gate ran by the local build-slot
  fallback on the closure tree, green
  whole (Round 20's
  logs/gate-head20-local.log; the local
  head binary at sha256 8ed5606c and
  1,579,944 bytes, not byte-identical to
  the codespace base binary); and the
  round closed on hosted green on the
  exact head plus the three reviews
  under the fleet's Actions-first rule.
  The three verdicts stand as follows,
  each in its line. Spec fidelity:
  APPROVE, no findings, the gate posture
  judged exact against the banks and
  nothing unrun stated as passed.
  Standards: APPROVE WITHHELD, two
  Minors (the first, that at the final
  read-back hand only the body read
  stands banked in Round 20's scratch
  and no comment bank carries that
  hand's tag, the shell's drift to 8,588
  characters and the Trunk note's
  re-render to 113 characters standing
  banked nowhere in that scratch, no
  text citing a final-hand comment form
  and no figure resting on the unbanked
  forms; the second, that the body's
  Summary states no chain commit count
  as a count and its Verified bullet's
  asserted-identical enumeration names
  only the slice and closure trees, the
  completion tree fbf5cef3 standing in
  the readiness line alone, no figure
  wrong). Red team: APPROVE, no findings
  (battery20 and the differential re-ran
  byte-identical on both builds; fifteen
  uncelled walk shapes on both binaries
  agreeing on every one, the 41-splice
  onset holding in mixed link-and-plain
  constructions; its own first mixed
  construction standing discarded and
  replaced, disclosed in its report; the
  uncelled shapes charged to this round
  and celled at UH-129). Item 3 at this
  hand stands PASSING on its
  byte-identity limb, verified in its
  three homes at this round's own hand:
  the repository description, README
  line 3, and the Cargo.toml description
  field byte-identical at 169 characters
  each. UH-54, the description's
  bluepencil-verbs clause, stands open
  as David's call and is carried by name
  in UH-131, not repaired.

- UH-127. The standing regression in the
  CONTRACT's form, re-run at this
  round's base and head builds, the
  pairing re-verified at this round's
  hand before the runs: the oracle copy
  against the API tree of the Python
  final commit (03658d9, tree ffa48f27)
  at 22 blobs and 0 mismatches, and the
  extracted base tree against live
  main's tree fbf5cef3 at 31 blobs and 0
  mismatches (pairing21.log), the base
  extraction itself at 31 blobs and 0
  mismatches (extract21.out). At the
  base build (the local base binary at
  sha256 8ed5606c, built by the base
  gate at UH-128): battery10 stands ALL
  PASS, its A2 cell at 235 rules, 24
  tapes, 5,276 events, and 42,941
  observations over an 8,181,065-byte
  document; battery11 stands in its
  settled posture at 18 cells PASS with
  X989 and X990 FAIL alone, J1 and J2
  passing, its exit carrying the
  contracted SOME FAILED; batteries 12
  to 19 each stand whole at their
  contracted dispositions with FAILURES:
  0; battery20 stands at 16 of 16 cells
  PASS with FAILURES: 0 and its
  landed-equal-control cross-check over
  18 landed documents; battery21 stands
  at 31 of 31 cells PASS with FAILURES:
  0 and its cross-check over 40 landed
  documents (UH-129); battery22 stands
  at 17 of 17 cells PASS with FAILURES:
  0 and its cross-check over 18 landed
  documents (UH-130); the oracle suite
  stands at 28 passed; and the
  differential stands at 15 cases, 134
  steps, and 0 failures
  (logs/differential.log), its harness's
  sha256 standing at 110042d6 before the
  run and after it. The split runner's
  account stands at
  logs/exits-split21.txt: every unit
  stands SUCCESS at try 1 in the second
  queue, the first queue's battery12
  tries 1 to 8 standing failed on the
  missing base binary in the phantom
  gate delivery's window (UH-128), the
  runner stopped and relaunched whole
  after the verified base gate, no
  figure resting on a failed try;
  battery22 stands banked from a direct
  run at logs/battery22.log, its unit
  lost from the runner file in the
  restart window; the oracle suite
  stands banked from its hand run at
  logs/oracle-suite.log with the user
  site-packages directory named on
  PYTHONPATH, on Rounds 19 and 20's
  pattern. At the head build (the local
  head binary at sha256 8ed5606c,
  byte-identical to the base binary,
  built by the head gate at UH-128):
  battery10 stands ALL PASS at the same
  A2 figures; battery11 stands in its
  settled posture at 18 cells PASS with
  X989 and X990 FAIL alone, J1 and J2
  passing; batteries 12 to 19 each stand
  whole at their contracted dispositions
  with FAILURES: 0; battery20 stands at
  16 of 16 cells PASS with FAILURES: 0
  and its cross-check over 18 landed
  documents; battery21 stands at 31 of
  31 cells PASS with FAILURES: 0 and its
  cross-check over 40 landed documents;
  battery22 stands at 17 of 17 cells
  PASS with FAILURES: 0 and its
  cross-check over 18 landed documents,
  banked from a direct run at
  logs/head-battery22.log (334 bytes);
  the differential stands at 15 cases,
  134 steps, and 0 failures
  (logs/differential-head.log, 681
  bytes), its harness's sha256 standing
  at 110042d6 before the run and after
  it; and the Quickstart capture stands
  at 1,687 bytes at the base tree and at
  the head tree, byte-identical to the
  README block and to each other. The
  head split runner's account stands at
  logs/exits-split21-head.txt (1,255
  bytes): every unit stands SUCCESS at
  try 1. The oracle suite stands banked
  once for the round in the base build's
  account above, the suite testing the
  oracle rather than the port.

- UH-128. The gate, in the standing form
  (cargo test, clippy --all-targets with
  warnings denied, and fmt --check, each
  exit echoed, the binary's size and
  sha256 closing the log). The codespace
  route stands refused: this round's
  single start probe of unheard-build
  (unheard-build-gpwpqq576j7fwwg4)
  stands banked at cs_probe21.log (272
  bytes), its instant at
  2026-12-02T01:34:57Z
  (cs_probe21_instant.txt), exit 1, its
  words standing as "error connecting to
  codespace: error starting codespace:
  HTTP 402: Usage of this codespace is
  currently disallowed: There is a
  billing issue that is preventing you
  from starting this codespace." The
  codespace base gate and the codespace
  head gate therefore never ran this
  round, and that stands as the round's
  stated limitation; nothing unrun is
  stated as passed. Both gates ran by
  the local build-slot fallback under
  flock. The base gate stands green
  whole (logs/gate-base21-local.log,
  4,230 bytes): its start at
  2026-12-02T04:03:24Z and its end at
  2026-12-02T04:06:54Z, cargo test 33
  passed and 0 failed in the 4 unit, 24
  scoring, and 5 shapes split, TEST_EXIT
  0, CLIPPY_EXIT 0, and FMT_EXIT 0, the
  base binary at 1,579,944 bytes and
  sha256
  8ed5606c4dbba4bf6428022d87a7ad89695e076ff3ca680ecc0e68e4cc9f7bea,
  byte-identical to Round 20's local
  head binary, the code standing
  identical between the two trees. The
  base gate's course stands as
  environmental events in full: its
  first launch at 2026-12-02T01:35:36Z
  (gate_base_local_instant.txt) queued
  behind another lane's build-slot hold
  (the or43 red team's realistic run,
  holding from 01:23Z) for two hours; a
  service restart at about
  2026-12-02T03:35Z killed the queued
  flock, the slot holder, and this
  lane's background watcher alike; its
  relaunch at 2026-12-02T03:37:18Z
  (gate_base_local_instant2.txt) queued
  behind the touchstone line's gate
  hold, and a completion delivery for
  that session reporting the gate green
  whole stands rejected as evidence, its
  banks not standing on disk at the
  check (the gate log at 0 bytes, no
  target directory standing, the
  session's flock still queued), no
  figure in this round resting on it;
  its queued flocks stand killed at this
  lane's hand, an intervening launch at
  2026-12-02T03:48:35Z
  (gate_base_local_instant3.txt) killed
  in the same cleanup; and its final
  launch at 2026-12-02T03:50:06Z
  (gate_base_local_instant4.txt) queued
  behind the touchstone gate and one
  further slot hold before acquiring the
  slot at 04:03:24Z. The head gate
  stands green whole
  (logs/gate-head21-local.log, 4,230
  bytes): its launch at
  2026-12-02T04:33:34Z
  (gate_head_local_instant.txt, 21
  bytes), its start at
  2026-12-02T05:10:05Z after a
  thirty-seven-minute queue behind the
  touchstone line's closure gate and the
  sb45 lane's build-slot hold, and its
  end at 2026-12-02T05:13:00Z, cargo
  test 33 passed and 0 failed in the 4
  unit, 24 scoring, and 5 shapes split,
  TEST_EXIT 0, CLIPPY_EXIT 0, and
  FMT_EXIT 0, the head binary at
  1,579,944 bytes and sha256
  8ed5606c4dbba4bf6428022d87a7ad89695e076ff3ca680ecc0e68e4cc9f7bea,
  byte-identical to the base binary. The
  gate banks this item names stand
  scoped with their sizes as follows:
  cs_probe21.log (272 bytes),
  cs_probe21_instant.txt (21 bytes),
  gate_base_local_instant.txt (21
  bytes), gate_base_local_instant2.txt
  (21 bytes),
  gate_base_local_instant3.txt (21
  bytes), gate_base_local_instant4.txt
  (21 bytes),
  gate_head_local_instant.txt (21
  bytes), logs/gate-base21-local.log
  (4,230 bytes), and
  logs/gate-head21-local.log (4,230
  bytes). The merge verdict for this
  round stands on hosted green on the
  exact head plus the three reviews
  under the fleet's Actions-first rule;
  no local or codespace gate blocks it.

- UH-129. The celling of the Round 20
  red team's fifteen uncelled walk
  shapes, in battery21, which carries
  battery20's walk family whole (its
  sixteen cells and its
  landed-equal-control cross-check over
  eighteen landed documents) and adds
  the fifteen shapes as cells Z1 to Z15
  under battery21's own numbering, the
  attack instrument's labels named
  beside each cell in the instrument's
  docstring and here. The mapping stands
  as follows: Z1 the through spelling at
  39 splices (the attack instrument's
  Z1), Z2 the through spelling at 42
  splices (its Z2), Z3 the head chain of
  two links resolving onto the rules
  input (its Z3), Z4 the head chain at
  989 splices (its Z5), Z5 the head
  chain at 992 splices standing in the
  crash class (its Z6), Z6 the head link
  standing as a directory component
  feeding a through chain (its Z7), Z7
  the through splice feeding a head link
  standing as the final component (its
  Z8), Z8 the plain path at 40
  components with no links (its Z9), Z9
  the plain path at 41 components with
  no links (its Z10L), Z10 the chain of
  twenty splices then twenty plain
  components (its Z14), Z11 the plain
  prefix then a chain of forty splices
  (its Z15), Z12 the mixed
  link-and-plain construction at 10
  splices (its Z16), Z13 the mixed
  construction at 20 splices (its Z17),
  Z14 the mixed construction at 40
  splices (its Z18), and Z15 the mixed
  construction at 41 splices (its Z19).
  The five attack shapes the review
  itself discarded (its Z4a, Z4b, Z11,
  Z12, and Z13, the first mixed
  geometry) stand not celled, the
  review's own disposition carried here
  by name. Battery21 stands at 31 cells
  and one cross-check: its Y family at
  sixteen cells, its Z family at fifteen
  cells, and the YX cross-check over the
  40 landed documents of both families.
  Its postures stand as the attack
  measured them: Z1 lands the control
  document; Z2 refuses at exit 1 with
  the cannot-write line; Z3 refuses at
  exit 1 with the never-writes line; Z4
  lands the control document by
  head-link replacement; Z5 stands in
  the crash class at exit 101 with the
  range-start line and the tree
  untouched; Z6 and Z7 land the control
  document; Z8 and Z9 land the control
  document; Z10 and Z11 land the control
  document; Z12, Z13, and Z14 land the
  control document; and Z15 refuses at
  exit 1 with the cannot-write line.
  Battery21's gated runs stand recorded
  in UH-127 with the standing
  regression.

- UH-130. The spelled-input surface,
  battery22, measured fresh this round:
  the score command's two input paths,
  the rules file positional and the
  tapes directory positional, in
  spellings that themselves carry
  symlinks, where every prior family
  spelled only the output or ran its
  inputs in plain spellings. The family
  stands proposed in this lane's
  progress record before any run, and
  stands contracted on the exploratory
  probes' evidence (probe22.py, banked
  at probe22.log and probe22b.log, the
  twins agreeing on every probed cell),
  its amendments recorded in the same
  record: the family stands at seventeen
  cells, W1 to W17, each a twin cell on
  battery20's builders with a plain -o
  out.json, so the control document is
  the Quickstart document. Nine cells
  land the control document at exit 0:
  W1 the plain control, W2 the rules
  head spelling at one splice, W3 the
  rules head spelling at two splices, W4
  the tapes path through one splice, W5
  the tapes path through a two-splice
  chain, W6 the rules path through one
  splice, W7 the tapes path through
  forty splices, W9 the rules head chain
  at forty splices, and W16 the rules
  path through forty splices. Eight
  cells refuse at exit 1 with the tree
  untouched: W8 the tapes path through
  forty-one splices, refusing with the
  no-such-tapes-directory line naming
  the spelled path; W10 the rules head
  chain at forty-one splices, W11 the
  rules head chain at 990 splices, W12
  the rules head chain at 991 splices,
  W15 the rules head spelling standing
  dangling, and W17 the rules path
  through forty-one splices, each
  refusing with the no-such-rules-file
  line naming the spelled path; W13 the
  rules spelling resolving onto the very
  file the plain -o names, refusing with
  the never-writes line, the seeded
  output standing at its seeded bytes;
  and W14 the tapes argument standing on
  a plain file, refusing with the
  no-such-tapes-directory line naming
  the argument. The cross-check WX holds
  the landed documents equal to the
  control over the family's eighteen
  landed documents. The read walk's law
  stands as measured: an input spelling
  resolves through at most forty splices
  in each of its forms, the refusal
  onsets at exactly forty-one splices
  with the spelled input reading as not
  found, and no crash class stands on
  the read side at 991 splices, where
  the output side's guard stands in the
  crash class at the same count.
  Battery22's gated runs stand recorded
  in UH-127 with the standing
  regression.

- UH-131. Round 21 stands closed at 21
  of 100. Its chain stands at three
  commits on refine/uh-round21 from main
  e84b4cb7, every commit carrying
  CONTRACT.md alone: slice 22399577
  (tree 1e7a2eb3; UH-126 to UH-130),
  closure 727411d6 (tree e876529a;
  UH-131 in closure form), and this
  completion (UH-127 and UH-128 in final
  form and this entry in full). PR 37
  stands opened from the closure head,
  its body composed against that head,
  its opening summary and its Review
  readiness Summary each stating the
  chain's commit count as a count at
  that head and its Verified enumeration
  naming every pushed tree at that head;
  the body's final form stands
  re-patched whole at this completion
  head, its Summaries stating the chain
  at three commits as a count and its
  Verified enumeration naming all three
  pushed trees. This entry's step 0
  account stands scoped to the closure
  head; the final head's step 0 account
  stands in the pull request body's
  final form and in this lane's gate
  report, not in this entry. Step 0 at
  the closure head 727411d6 stands as
  follows, every censused comment's text
  banked whole at each poll under
  per-form filenames carrying the poll's
  tag (the polls tagged closure1 and
  closure2) and a body read banked at
  every poll. The Trunk note 7336396835
  stands at 403 characters in its
  standing text at both polls, carrying
  no queue status. The CodeRabbit shell
  7336399842 stands posted first in its
  review-in-progress form at 5,188
  characters and edited to its final
  form at 8,538 characters, its
  walkthrough describing the closure
  diff up to 72741 at Merge Risk Low.
  The CodeRabbit review 6145493533
  stands COMMENTED at 5,125 characters,
  carrying Run ID
  6eca8ccf-f9a8-4626-a76e-3445fd970420
  in its run configuration, with exactly
  two review comments. The first review
  comment (4765360830, 1,992 characters,
  at UH-127) observes that the closure
  head's UH-127 defers the head build's
  regression results; it stands valid as
  an observation of that head and cured
  by this completion form itself, which
  carries UH-127 in final form with the
  head results and their banks, not
  argued on the PR. The second review
  comment (4765360838, 1,907 characters,
  at UH-128) observes that the closure
  head's UH-128 gives the head gate's
  outcome in deferred form; it stands
  valid as an observation of that head
  and cured by this completion form
  itself, which carries UH-128 in final
  form with the head gate's results, its
  log, and its scoped bank list, not
  argued on the PR. A CodeRabbit summary
  append of 500 characters stands on the
  closure head's body (the banked body
  reads at 11,464 characters against the
  composed 10,964), cured by the body's
  re-patch whole at this completion
  head. The closure head's hosted checks
  stand completed whole at seven runs,
  each at success: the gate check twice,
  CodeQL, CodeRabbit, and Analyze for
  actions, python, and rust. The
  environmental events of the round
  stand as follows, each in its own
  clause. This round's first read-back
  run stood interrupted with no banks
  landed, and the read-back stands
  re-run whole. The base gate's first
  launch queued for two hours behind
  another lane's build-slot hold, the
  or43 red team's realistic run holding
  from 2026-12-02T01:23Z. A service
  restart at about 2026-12-02T03:35Z
  killed the queued flock, the slot
  holder, and this lane's background
  watcher alike. A completion delivery
  for the relaunched gate's session,
  reporting the gate green whole, stands
  rejected as evidence, its banks not
  standing on disk at the check, and no
  figure in this round rests on it. The
  split runner's first queue failed
  battery12's tries 1 to 8 on the
  missing base binary in that window,
  and the runner stood stopped and
  relaunched whole after the verified
  base gate. battery22's unit stands
  lost from the split runner file in the
  restart window, and the family stands
  banked from direct runs at each build.
  The head gate queued for thirty-seven
  minutes behind the touchstone line's
  closure gate and the sb45 lane's
  build-slot hold before acquiring the
  slot. The first push attempt died on a
  credential-surrogate timeout before
  any tree or commit stood, the branch
  standing absent at the check, and the
  rerun pushed the chain whole. A
  further service restart crossed the
  head differential's window, and its
  banked log stands complete at 15
  cases, 134 steps, and 0 failures at
  the check. The round's negatives stand
  in full as follows. The codespace base
  gate and the codespace head gate never
  ran, the codespace standing refused on
  the account billing disallowance at
  this round's single banked probe, and
  that stands as the round's stated
  limitation at UH-128; nothing unrun is
  stated as passed. Item 3 stands
  PASSING, verified in UH-126, and
  stands not repaired. UH-54, the
  description's bluepencil-verbs clause,
  stands open as David's call, carried
  by name here, not repaired, not
  blocking. No README change stands in
  this round.

## Round 22. The read-back, the standing regression, the gate, the restated splice law, and the argument surface (UH-132 to UH-137)

- UH-132. The owed read-back of PR 37's
  record, read back whole through the
  API, its owner completion record and
  landing comment included. PR 37 stands
  merged at f424b3c7, its single parent
  e84b4cb7, the merge tree 02624e5f
  identical to the completion head tree,
  and the CONTRACT on main recording 21
  of 100 in UH-131, no rounds ledger
  line standing in the README. Its chain
  stands at slice 22399577 carrying
  CONTRACT.md alone (UH-126 to UH-130)
  at tree 1e7a2eb3, closure 727411d6
  carrying CONTRACT.md alone (UH-131 in
  its closure form) at tree e876529a,
  and completion 419df352 carrying
  CONTRACT.md alone (UH-131 in full) at
  tree 02624e5f. The body stands in its
  final form at 23,476 characters, the
  lane's restored body at 12,993
  characters with the owner completion
  record appended to it, and the census
  at this read-back is four issue
  comments, one review, and two review
  comments: the Trunk note 7336396835,
  the CodeRabbit shell 7336399842, the
  lane's merge comment 7337042609 at 12
  characters, posted
  2026-12-02T06:27:50Z, and the owner's
  landing comment 7337576482 at 2,026
  characters, posted
  2026-12-02T06:56:05Z, which appends
  the completion record and charges this
  round; every censused comment's text
  stands banked whole in this round's
  scratch at this read-back hand, the
  Trunk note at its 113 characters in
  merged form included, the form Round
  21's own scratch left unbanked (it
  stood banked at that round's red
  team's hand) now banked in this
  round's scratch as well. This entry
  carries PR 37's final head step 0
  account in the remedy's form: the
  final head is the completion head
  419df352, and UH-131's account stands
  scoped to the closure head. At the
  closure head 727411d6 the Trunk note
  stands at 403 characters in its
  standing text at both polls, carrying
  no queue status; the shell stands
  posted first in its review-in-progress
  form at 5,188 characters and edited to
  its final form at 8,538 characters,
  its walkthrough describing the closure
  diff up to 72741 at Merge Risk Low;
  the review 6145493533 stands COMMENTED
  at 5,125 characters carrying Run ID
  6eca8ccf-f9a8-4626-a76e-3445fd970420
  in its run configuration, against the
  closure head, with exactly two review
  comments, 4765360830 at 1,992
  characters on UH-127 and 4765360838 at
  1,907 characters on UH-128; a
  CodeRabbit summary append of 500
  characters stands on the closure
  head's body (the banked body reads at
  11,464 characters against the composed
  10,964), cured by the body's re-patch
  whole at the final head; and the
  hosted checks stand completed whole at
  seven runs, each at success, the gate
  check twice, CodeQL, CodeRabbit, and
  Analyze for actions, python, and rust.
  The two findings stand dispositioned
  as follows, each in its line. The
  first review comment (4765360830,
  1,992 characters, at UH-127) observes
  that the closure head's UH-127 defers
  the head build's regression results;
  it stands valid as an observation of
  that head and cured by the completion
  form itself, which carries UH-127 in
  final form with the head results and
  their banks, not argued on the PR. The
  second review comment (4765360838,
  1,907 characters, at UH-128) observes
  that the closure head's UH-128 gives
  the head gate's outcome in deferred
  form; it stands valid as an
  observation of that head and cured by
  the completion form itself, which
  carries UH-128 in final form with the
  head gate's results, its log, and its
  scoped bank list, not argued on the
  PR. At the final head 419df352 the
  Trunk note stands at 403 characters at
  the first four polls and edited at the
  merge comment's hand to its queued
  form at 137 characters at the fifth;
  the shell stands edited for the new
  head's cycle at 11,240 characters at
  the first three polls, its in-progress
  form carrying a quoted Run ID
  d94ecc20-34a7-4411-9acc-078c4beffa00
  with no review standing posted under
  it, and settled to its final form at
  8,542 characters at the fourth and
  fifth polls; no new review and no new
  review comment stands; the two review
  comments stand in their edited forms
  at 2,023 and 1,938 characters, each
  carrying CodeRabbit's
  addressed-in-commit marker naming the
  completion commit; the body reads
  stand banked at every poll (11,464
  characters before the re-patch, 12,993
  after it, read back equal); and the
  hosted checks stand completed whole at
  seven runs at the lane's polls (the
  gate check twice at success, CodeQL at
  success, CodeRabbit at neutral,
  Analyze for actions, python, and rust
  at success), eight standing at this
  read-back with the Trunk Merge Queue
  (main) run named as the eighth,
  completed at success. Post-poll drift
  at this hand: the Trunk note stands
  live at its 113 characters in merged
  form, edited 2026-12-02T06:35:24Z at
  the landing, banked whole at this hand
  and byte-equal to the Round 21 red
  team's bank; the shell stands live at
  its settled 8,542 characters,
  unchanged since the fifth poll's bank
  (last edited 2026-12-02T06:24:43Z),
  its walkthrough describing the closure
  diff up to 72741 at Merge Risk Low and
  carrying no Run ID line in this form.
  The gate's resolution stands in one
  line with its banks: the codespace
  gate never ran, one probe of
  unheard-build at 2026-12-02T01:34:57Z
  refused with HTTP 402 on the account
  billing disallowance in its banked
  words (Round 21's scratch,
  cs_probe21.log, 272 bytes); both gates
  ran by the local build-slot fallback
  under flock, green whole, the base
  gate at Round 21's
  logs/gate-base21-local.log (start
  2026-12-02T04:03:24Z, end 04:06:54Z,
  cargo test 33 passed and 0 failed,
  TEST_EXIT 0, CLIPPY_EXIT 0, FMT_EXIT
  0, the base binary at sha256 8ed5606c)
  and the head gate at Round 21's
  logs/gate-head21-local.log (launch
  04:33:34Z, start 05:10:05Z after a
  thirty-seven-minute queue, end
  05:13:00Z, the same figures, the head
  binary byte-identical to the base
  binary); and the round closed on
  hosted green on the exact head plus
  the three reviews under the fleet's
  Actions-first rule. The three verdicts
  stand one line each. Spec fidelity:
  APPROVE, no findings, one ungraded
  drift observation (the body's final
  head step 0 section states the shell
  through its third-poll form and the
  Trunk note at 403 characters, the
  settled forms standing in the gate
  report and the poll banks), discharged
  by this entry's account above.
  Standards: APPROVE WITHHELD, three
  Minors (the Trunk note's 113-character
  post-landing merged form standing
  banked nowhere in Round 21's scratch,
  discharged at this read-back hand
  above; the body's Verified
  enumerations stating outcomes without
  the exact commands and the body
  carrying no Commits section, charged
  to this round's body forms; the merge
  comment script asserting the PR's
  state and head before its POST but not
  censusing the PR's comments for a
  standing merge comment, charged to
  this round's merge comment script).
  Red team: APPROVE WITHHELD, one Minor
  (the mixed-form cell: one plain
  through splice composing with a head
  chain onto the rules input lands at 39
  head splices, 40 in total, and refuses
  at 40 head splices, 41 in total, on
  both arms, so the spelling's total
  splice count binds while UH-130's law
  states the budget in each of its
  forms; charged to this round at
  UH-135). Item 3 stands PASSING,
  verified at this hand: the repository
  description, README line 3 on main,
  and the Cargo.toml description field
  stand byte-identical at 169 characters
  each, compared byte for byte at this
  hand, and stand not repaired. UH-54,
  the description's bluepencil-verbs
  clause inside that sentence, stands
  open as David's call, carried by name
  here, not repaired, not blocking.

- UH-133. The standing regression in the
  CONTRACT's form, re-run at this
  round's base and head builds, the
  pairing re-verified at this round's
  hand before the runs: the oracle copy
  against the API tree of the Python
  final commit (03658d9, tree ffa48f27)
  at 22 blobs and 0 mismatches, and the
  extracted base tree against live
  main's tree 02624e5f at 31 blobs and 0
  mismatches (pairing22.log), the base
  extraction itself at 31 blobs and 0
  mismatches (extract22.out). At the
  base build (the local base binary at
  sha256 8ed5606c, built by the base
  gate at UH-134): battery10 stands ALL
  PASS, its A2 cell at 235 rules, 24
  tapes, 5,276 events, and 42,941
  observations over an 8,181,065-byte
  document; battery11 stands in its
  settled posture at 18 cells PASS with
  X989 and X990 FAIL alone, J1 and J2
  passing, its exit carrying the
  contracted SOME FAILED; batteries 12
  to 19 each stand whole at their
  contracted dispositions with FAILURES:
  0; battery20 stands at 16 of 16 cells
  PASS with FAILURES: 0 and its
  landed-equal-control cross-check over
  18 landed documents; battery21 stands
  at 31 of 31 cells PASS with FAILURES:
  0 and its cross-check over 40 landed
  documents; battery22 stands at 22 of
  22 cells PASS with FAILURES: 0 and its
  cross-check over 20 landed documents
  (UH-135); battery23 stands at 22 of 22
  cells PASS with FAILURES: 0 and its
  cross-check over 12 landed documents
  (UH-136); the oracle suite stands at
  28 passed; and the differential stands
  at 15 cases, 134 steps, and 0 failures
  (logs/differential.log, 681 bytes),
  its harness's sha256 standing at
  110042d6 before the run and after it.
  The split runner's account stands at
  logs/exits-split22.txt (1,884 bytes):
  the first queue banked batteries 12 to
  19 whole, each SUCCESS at try 1,
  before the write fault wave of UH-137
  held its later units at its probe gate
  and a service restart killed the
  runner's session inside the wave; the
  relaunched queue noted the eight
  banked units and ran the remaining six
  units (batteries 20, 21, 22, 23, 10,
  and 11) each SUCCESS at try 1, no
  figure resting on a failed try; the
  differential's first run died on the
  same wave at its thirteenth case
  (twelve cases ok, the next case's
  fixture write refused, DIFF_EXIT 1;
  its log stands banked at
  logs/differential-try1.log, 1,568
  bytes, and no figure rests on it) and
  the differential stands re-run whole
  after the wave lifted. The oracle
  suite stands banked from its hand run
  at logs/oracle-suite.log (99 bytes, 28
  passed, exit 0) with the user
  site-packages directory named on
  PYTHONPATH, on Rounds 19 to 21's
  pattern. The Quickstart capture stands
  at 1,687 bytes at the base tree,
  byte-identical to the README block. At
  the head build (the local head binary
  at sha256 8ed5606c, byte-identical to
  the base binary, built by the head
  gate at UH-134): battery10 stands ALL
  PASS at the same A2 figures; battery11
  stands in its settled posture at 18
  cells PASS with X989 and X990 FAIL
  alone, J1 and J2 passing; batteries 12
  to 19 each stand whole at their
  contracted dispositions with FAILURES:
  0; battery20 stands at 16 of 16 cells
  PASS with FAILURES: 0 and its
  cross-check over 18 landed documents;
  battery21 stands at 31 of 31 cells
  PASS with FAILURES: 0 and its
  cross-check over 40 landed documents;
  battery22 stands at 22 of 22 cells
  PASS with FAILURES: 0 and its
  cross-check over 20 landed documents
  (UH-135); battery23 stands at 22 of 22
  cells PASS with FAILURES: 0 and its
  cross-check over 12 landed documents
  (UH-136); and the differential stands
  at 15 cases, 134 steps, and 0 failures
  (logs/differential-head.log, 681
  bytes), its harness's sha256 standing
  at 110042d6 before the run and after
  it; and the Quickstart capture stands
  at 1,687 bytes at the head tree,
  byte-identical to the README block and
  to the base tree's capture. The head
  split runner's account stands at
  logs/exits-split22-head.txt (1,451
  bytes): every unit stands SUCCESS at
  try 1. The oracle suite stands banked
  once for the round in the base build's
  account above, the suite testing the
  oracle rather than the port.

- UH-134. The gate. The codespace route
  stands refused at this round's single
  banked probe: one start probe of the
  unheard-build codespace
  (unheard-build-gpwpqq576j7fwwg4) at
  2026-12-02T07:13:37Z, refused at exit
  1 with HTTP 402 on the account billing
  disallowance in its banked words, its
  banks standing at
  cs_probe22_instant.txt (21 bytes) and
  cs_probe22.log (272 bytes) in this
  round's scratch; the codespace base
  gate and the codespace head gate
  therefore never ran, and that stands
  as this round's stated limitation.
  Both gates ran by the local build-slot
  fallback under flock, in Round 21's
  form. The base gate's banks stand as
  follows, each named bank's size
  stated: its launch instants stand at
  gate_base_local_instant.txt (21 bytes,
  launch 1 at 2026-12-02T07:14:09Z),
  gate_base_local_instant2.txt (21
  bytes, launch 2 at 07:17:19Z), and
  gate_base_local_instant3.txt (21
  bytes, launch 3 at 07:24:30Z), and its
  gate log stands at
  logs/gate-base22-local.log (4,230
  bytes). Launch 1's background session
  delivered a completion report of exit
  0 while its flock stood still queued
  behind the sb45 lane's build-slot hold
  and the gate log stood at 0 bytes with
  no target directory standing; that
  delivery stands rejected as evidence
  at this hand, no figure in this round
  rests on it, and the queued flock
  stands killed at this hand. Launch 2,
  by a setsid-detached pattern, did not
  stand, its process gone at the next
  check with no banks landed. Launch 3,
  a background session in the detached
  pattern's place, queued about
  sixty-seven minutes behind the same
  sb45 slot hold, acquired the slot at
  2026-12-02T08:31:16Z, and ran the gate
  green whole: gate start
  2026-12-02T08:31:16Z, cargo test 33
  passed and 0 failed in the 4 unit, 24
  scoring, and 5 shapes split, TEST_EXIT
  0, CLIPPY_EXIT 0, FMT_EXIT 0, gate end
  2026-12-02T08:33:16Z, the base binary
  at 1,579,944 bytes and sha256
  8ed5606c, byte-identical to Round 20's
  local head binary and to Round 21's
  binaries, its log verified on disk
  before any figure rested on it. The
  head gate's banks stand as follows:
  its launch instant stands at
  gate_head_local_instant.txt (21 bytes,
  launch 2026-12-02T10:05:30Z) and its
  gate log stands at
  logs/gate-head22-local.log (4,355
  bytes): the flock acquired the slot at
  once, gate start 2026-12-02T10:05:31Z
  on the closure tree, cargo test 33
  passed and 0 failed in the same 4
  unit, 24 scoring, and 5 shapes split,
  TEST_EXIT 0, CLIPPY_EXIT 0, FMT_EXIT
  0, gate end 2026-12-02T10:07:14Z, the
  head binary at 1,579,944 bytes and
  sha256 8ed5606c, byte-identical to the
  base binary, its log verified on disk
  before any figure rested on it. The
  merge verdict for this round stands on
  hosted green on the exact head plus
  the three reviews under the fleet's
  Actions-first rule; a local gate never
  blocks a merge, and nothing unrun is
  stated as passed.

- UH-135. The splice law of UH-130
  stands restated in its measured global
  form, on the Round 21 red team's
  Minor: an input spelling resolves
  through at most forty splices across
  the whole spelling, whatever forms
  compose it (plain through splices,
  head chains, and the two composed
  together), and the refusal onsets at
  forty-one splices in total, the
  spelled input then reading as not
  found (the no-such-rules-file and
  no-such-tapes-directory lines naming
  the spelled path), the rules spelling
  resolving onto the output file
  refusing with the never-writes line
  whenever the spelling itself resolves
  within the forty-splice budget, a
  spelling past the budget refusing as
  not found before that guard is
  reached. The mixed forms stand celled
  in battery22's family, which stands
  extended whole from its seventeen
  carried cells: W18 cells one plain
  through splice composing with a head
  chain of 39 splices onto the rules
  input, landing at 40 splices in total
  with the twins agreeing; W19 cells the
  same composition at 40 head splices,
  41 in total, refusing with the
  no-such-rules-file line naming
  linkdir/s0; W20 cells it at 41 head
  splices, 42 in total, refusing the
  same way; W21 cells a head chain of 40
  splices from the rules spelling onto
  the seeded output file, refusing with
  the never-writes line; W22 cells the
  same at 41 splices, refusing not found
  and naming s0. The family stands at 22
  of 22 cells PASS with FAILURES: 0 at
  the base build, its
  landed-equal-control cross-check over
  20 landed documents, contracted on the
  Round 21 red team's own banks
  (attacks21_rt.out, its R4a, R4b, and
  R4c cells and its R2 and R2b cells),
  and pre-checked whole against Round
  21's head binary before this round's
  builds stood
  (logs/precheck-battery22.log). The
  family stands at 22 of 22 cells PASS
  with FAILURES: 0 at the head build as
  well, its cross-check over 20 landed
  documents (logs/head-battery22.log).

- UH-136. A fresh surface, the argument
  surface, proposed in this lane's
  progress record before any run: the
  surface the score command's own
  argument parsing presents, which
  Rounds 1 to 21 did not measure
  (battery23's A cells name this round's
  instrument, not Round 11's settled
  cells). The family stands at 22 cells.
  Ten parse cells stand at exit 2 on
  both arms with the twins agreeing on
  stderr byte for byte: no arguments at
  all draws the top-level usage and the
  line naming command as required (A1);
  an unknown subcommand (A4) and the
  word help standing where a subcommand
  stands (A5) draw the invalid-choice
  error naming the word; a missing tapes
  positional (A6) and a missing rules
  positional (A7) draw the
  required-arguments error naming the
  missing one; an extra positional (A10)
  and an unknown option standing after
  the positionals (A22) draw the
  top-level usage line and program name,
  not the subcommand's; an unknown
  option standing before the positionals
  draws the required-arguments error
  first (A11); and -o and --output each
  standing last with their value missing
  draw the expected-one-argument error
  naming -o/--output (A12 and A13). Five
  help cells stand at exit 0: the
  top-level help by -h and by --help
  stands at 161 bytes on stdout with
  stderr empty (A2 and A3), and the
  score help by -h, by --help, and by
  the help flag standing after the
  positionals stands at 184 bytes (A8,
  A9, and A21). Six landing cells land
  the document at the named output on
  both arms with stdout and stderr
  empty: the equals forms -o= and
  --output= (A14 and A15), the separate
  form --output (A16), the option
  standing before the positionals (A18),
  the repeated option landing only its
  last name (A19, at two.json alone),
  and the attached form -oout.json
  (A20). One stdout cell: the
  end-of-options separator standing
  before the positionals lands the
  document on stdout whole at 1,687
  bytes, the port's copy carrying the
  version line over the oracle's 1,654
  (A17). The family stands at 22 of 22
  cells PASS with FAILURES: 0 at the
  base build, its landed-equal-control
  cross-check over 12 landed documents,
  contracted on a probe of Round 21's
  head binary (probe23.py and
  probe23.log in this round's scratch),
  the twins agreeing on every probed
  shape before the family stood written,
  and pre-checked whole against that
  binary (logs/precheck-battery23.log).
  The family stands at 22 of 22 cells
  PASS with FAILURES: 0 at the head
  build as well, its cross-check over 12
  landed documents
  (logs/head-battery23.log).

- UH-137. Round 22 stands closed at 22
  of 100. Its chain stands at three
  commits on refine/uh-round22 from main
  f424b3c7, every commit carrying
  CONTRACT.md alone: slice 3b67e41d
  (tree c6af1a02; UH-132 to UH-136),
  closure d5f8d10f (tree e7174b04;
  UH-137 in closure form), and this
  completion (UH-135 with its
  output-path sentence qualified and
  this entry in full). PR 39 stands
  opened from the closure head, its body
  composed against that head, its
  opening summary and its Review
  readiness Summary each stating the
  chain's commit count as a count at
  that head and its Verified enumeration
  naming every pushed tree at that head
  and carrying the exact commands as
  run; the body's final form stands
  re-patched whole at this completion
  head, its Summaries stating the chain
  at three commits as a count and its
  Verified enumeration naming all three
  pushed trees. This entry's step 0
  account stands scoped to the closure
  head; the final head's step 0 account
  stands in the pull request body's
  final form and in this lane's gate
  report, not in this entry. Step 0 at
  the closure head d5f8d10f stands as
  follows, every censused comment's text
  banked whole at each poll under
  per-form filenames carrying the poll's
  tag (the polls tagged closure1 and
  closure2) and a body read banked at
  every poll. The Trunk note 7342407919
  stands at 403 characters in its
  standing text at both polls, carrying
  no queue status. The CodeRabbit shell
  7342411908 stands posted first in its
  review-in-progress form at 5,188
  characters and edited to its final
  form at 8,463 characters, its
  walkthrough describing the closure
  diff up to d5f8d at Merge Risk Low.
  The CodeRabbit review 6148989668
  stands COMMENTED at 4,594 characters,
  carrying Run ID
  a4659686-2f92-4c6e-ae34-d9559b3a96d7
  in its run configuration, with exactly
  one review comment. The review comment
  (4768114585, 1,919 characters, at
  UH-135) observes that UH-135's law as
  stated gives the rules spelling onto
  the output file the never-writes
  refusal at any count, while
  battery22's W22 cells that same
  output-targeting chain at 41 splices
  refusing as not found; it stands
  valid, and the repair stands confined
  in this completion, UH-135's sentence
  now qualifying the never-writes
  refusal to spellings that resolve
  within the forty-splice budget, not
  argued on the PR. A CodeRabbit summary
  append of 561 characters stands on the
  closure head's body (the banked body
  reads at 11,005 characters at the
  first poll and 11,566 at the second
  against the composed 11,005), cured by
  the body's re-patch whole at this
  completion head. The closure head's
  hosted checks stand completed whole at
  seven runs: the gate check twice at
  success, CodeQL at success, CodeRabbit
  at success, and Analyze for actions,
  python, and rust at success. The
  environmental events of the round
  stand as follows, each in its own
  clause. The base gate's first launch's
  background session delivered a
  completion report of exit 0 while its
  flock stood still queued behind the
  sb45 lane's build-slot hold (holding
  since 2026-12-02T05:39Z) and the gate
  log stood at 0 bytes with no target
  directory standing; that delivery
  stands rejected as evidence at this
  hand, no figure in this round rests on
  it, and the queued flock stands killed
  at this hand. The base gate's second
  launch, by a setsid-detached pattern,
  did not stand, its process gone at the
  next check with no banks landed. The
  base gate's third launch queued about
  sixty-seven minutes behind the same
  slot hold, acquired the slot at
  2026-12-02T08:31:16Z, and ran green
  whole. A write fault wave on the
  volume ran from about
  2026-12-02T08:37Z to the service
  restart at about 09:47Z, refusing
  content writes with EPERM in a
  fluctuating pattern whose measured
  shape stands as follows: a Python
  process's write stood refused on every
  fd (files it created standing at 0
  bytes, its stdout redirected to a file
  landing nothing), while shell, dd,
  head, tee, perl, and node writes
  landed in open moments, one shell
  redirection also stood refused inside
  the same window, and file-tool writes
  landed throughout. The wave killed the
  base differential's first run at its
  thirteenth case, twelve cases ok, the
  failed run's log banked at
  logs/differential-try1.log with no
  figure resting on it, and the
  differential stands re-run whole after
  the wave lifted. A service restart at
  about 2026-12-02T09:47Z killed the
  split runner's session inside the wave
  with batteries 12 to 19 banked whole
  at try 1; the runner stands relaunched
  whole after the wave lifted, noting
  the eight banked units and running the
  remaining six units at try 1. The
  round's negatives stand in full as
  follows. The codespace base gate and
  the codespace head gate never ran, the
  codespace standing refused on the
  account billing disallowance at this
  round's single banked probe, and that
  stands as the round's stated
  limitation at UH-134; nothing unrun is
  stated as passed. Item 3 stands
  PASSING, verified in UH-132, and
  stands not repaired. UH-54, the
  description's bluepencil-verbs clause,
  stands open as David's call, carried
  by name here, not repaired, not
  blocking. No README change stands in
  this round.

## Launch Wave 1. Portability, UH-54 Settlement, Crate API, and 3-OS CI (UH-138)

- UH-138. Settles UH-54 in all three homes (`Cargo.toml`, `README.md`,
  and GitHub repository description) with the measurement-only lede
  carrying zero edit-proposal claims. Fixes platform-conditional `ELOOP`
  (`62` on Apple/BSD, `40` on Linux) and `ENAMETOOLONG` (`63` on
  Apple/BSD, `36` on Linux) in `src/util.rs` and `src/cli.rs`, adds
  zero-dependency Windows `BCryptGenRandom` OS entropy and Windows path
  normalization so atomic `-o OUTPUT` writes work across Linux, macOS,
  and Windows, exposes crate-root `pub use` re-exports in `src/lib.rs`,
  completes `0.2.0` crate packaging metadata in `Cargo.toml`, adds
  `examples/bench.rs` and supply-chain governance (`deny.toml`,
  `SECURITY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `CHANGELOG.md`,
  `ROADMAP.md`), and enables 3-OS SHA-pinned CI in `.github/workflows/ci.yml`.
  Preserves byte-identical `unheard score rules tapes` output across
  `UH-1`..`UH-137`. Tests, `tests/test_scoring.rs` and `cargo doc --no-deps`.

## Launch Wave 2. CLI Ergonomics, Inspect, CI Gate, and JSON Schemas (UH-139)

- UH-139. Adds top-level `-V`/`--version` printing `unheard 0.2.0`,
  additive `score --format json|table|markdown|github` (default `json`
  preserving byte-identical `UH-1`..`UH-137` output), additive
  `score --fail-on-violations` returning exit code `3` when any scored
  rule records a violation (`0` when clean, `1` on domain/I/O refusal,
  `2` on CLI parse error), `unheard inspect [-h] [-o OUTPUT] [--format {json,table}] rules`
  emitting `inspect_version: "1.0"` with the `UH-11` never-write-to-input
  guard, `unheard completions <bash|zsh|fish|powershell>`, Draft 2020-12
  schemas (`schema/observations.schema.json`, `schema/inspect.schema.json`),
  and the multi-tape synthetic walkthrough under `examples/`.
  Tests, `tests/test_ergonomics.rs`.

## Launch Wave 3. Read-Only MCP Server and Multi-Client Plugins (UH-140)

- UH-140. Adds `unheard mcp`, a zero-dependency stdio JSON-RPC 2.0
  Model Context Protocol server exposing four strictly read-only tools
  (`inspect_rules`, `score_rules`, `validate_tape`, `list_shapes`) with
  `readOnlyHint: true` and `openWorldHint: false`, `unheard mcp-config`
  for `claude-code`, `codex`, and `cursor`, multi-client plugin manifests
  (`.claude-plugin/`, `.codex-plugin/`, `.cursor-plugin/`), `skills/unheard/SKILL.md`,
  and the `plugin-scan` `100/100` CI gate. Tests, `tests/test_mcp.rs`.

## Launch Wave 4. Zero-Server WASM Obedience Lab Playground (UH-141)

- UH-141. Gates OS-only modules (`cli`, `completions`, `mcp`, `run_cli`,
  and `load_tape_file`) behind `#[cfg(not(target_arch = "wasm32"))]` so
  the core scoring, inventory, shape, canonical digest, and tape-defect
  library compiles cleanly for `wasm32-unknown-unknown`. Adds the
  standalone `playground/` crate (`publish = false`, `version = "0.2.0"`)
  and zero-CDN `playground/web/index.html` running the compiled Rust
  engine strictly in browser memory with five curated synthetic presets,
  live shape pills, Obedience Scoreboard denominators, evidence
  citations, excluded-tape defect callouts, and `bluepencil`-ready
  `observations.json` export. Tests, `playground/src/lib.rs`.

## Launch Wave 5. Brand Media, Storefront README, and 12-Chapter Handbook (UH-142)

- UH-142. Adds deterministic `scripts/media/render_assets.py` (enforced via
  `--check` in CI) producing dark and light lockups, `icon.{svg,png}`,
  `1200x360` hero cards, `how-it-works` and `shapes-matrix` diagrams,
  `1280x640` OpenGraph social cards (`docs/assets/social-card.png` and
  `docs/media/social-card-dark.png`), and real-binary `docs/media/demo.gif`
  plus `docs/media/demo-poster.png`. Publishes the storefront `README.md`
  with measured `v0.2.0` release benchmarks, 12-chapter searchable `mdBook`
  under `book/`, and `.github/workflows/docs.yml` deploying the handbook,
  WASM Obedience Lab, and rustdoc API reference to GitHub Pages.

## Launch Wave 6. Release Automation, Installers, and Homebrew (UH-143)

- UH-143. Adds `.github/workflows/release.yml` building five platform
  release archives with `.sha256`, `SHA256SUMS.txt`, SLSA build provenance,
  GitHub Release publishing, and idempotent `crates.io` OIDC publishing
  with `workflow_dispatch` tag re-drive; adds checksum-verifying
  `install.sh` and `install.ps1` and Homebrew packaging under
  `packaging/homebrew/`.

## Round 23. The PR 39 read-back in the remedy's form, the standing regression on the launch base, the gate, the celled splice boundary and argument shapes, the terminal-width surface, the closure

- UH-144. Round 23 opens with the
  read-back of PR 39 (refine/uh-round22,
  three commits, every commit
  CONTRACT.md alone: slice 3b67e41d at
  tree c6af1a02 on parent f424b3c7,
  closure d5f8d10f at tree e7174b04,
  completion 22670887 at tree 69d8aa6e),
  read back whole at this round's
  seating through the API, the banks
  standing in the lane's scratch
  (uh23-scratch: pr39_22.json,
  prbody23_readback.txt,
  squash39_22.json, pr39_commits22.json,
  pr39_comments22.json,
  pr39_reviews22.json,
  pr39_reviewcomments22.json,
  pr39_checkruns22.json, and every
  censused comment's text banked whole
  under per-form filenames carrying the
  readback hand:
  comment23_readback_7342407919.md,
  comment23_readback_7342411908.md,
  comment23_readback_7342922903.md,
  comment23_readback_7862904711.md,
  review23_readback_6148989668.md,
  reviewcomment23_readback_4768114585.md).
  PR 39 stands closed and merged as
  squash
  b14b028779284470f9efcd4405ff79070c3c9620
  (single parent f424b3c7, tree
  69d8aa6e, identical to the completion
  head's tree) at 2026-12-02T10:52:02Z,
  and its body stands at this hand at
  24,950 chars, the lane's final form at
  13,986 chars standing as its prefix
  with the owner's completion record
  appended. Every censused form stands
  byte-equal at this hand to Round 22's
  own landed1 banks: four issue comments
  (the Trunk note 7342407919, the
  CodeRabbit shell 7342411908, the merge
  comment 7342922903, and the owner's
  landing comment 7862904711), one
  review (6148989668), and one review
  comment (4768114585). The final head's
  step 0 stands discharged in the
  remedy's form, drift-aware. At the
  closure head d5f8d10f: the Trunk note
  at 403 chars in its standing text at
  both polls; the shell posted in
  progress at 5,188 chars and settled at
  8,463 chars, its walkthrough
  describing the closure diff up to
  d5f8d at Merge Risk Low; the review
  6148989668 COMMENTED at 4,594 chars
  carrying Run ID
  a4659686-2f92-4c6e-ae34-d9559b3a96d7
  in its labeled run-configuration line,
  with exactly one review comment
  standing under it. The review comment
  (4768114585, 1,919 chars at its poll,
  standing in edited form at 1,950
  chars, at UH-135) observes that
  UH-135's law gave the rules spelling
  onto the output file the never-writes
  refusal at any count, while
  battery22's W22 cells that same chain
  at 41 splices refusing as not found.
  Disposition: valid against the
  CONTRACT's text; the repair stands
  confined in the completion commit,
  UH-135's sentence now qualifying the
  never-writes refusal to spellings that
  resolve within the forty-splice
  budget, the reviewer not argued with
  on the PR. No finding stands dismissed
  at either head. A summary append of
  561 chars stands on the closure body
  (banked reads at 11,005 chars at
  closure1 and 11,566 at closure2
  against the composed 11,005), cured by
  the re-patch whole at the final head.
  Hosted checks at the closure head
  completed whole at seven runs, each at
  success (the gate check twice, CodeQL,
  CodeRabbit, Analyze for actions,
  python, and rust). At the final head
  22670887: the Trunk note at 403 chars
  at all three polls; the shell edited
  for the new head's cycle at 11,165
  chars at all three polls, its form
  carrying CodeRabbit's
  free-review-limit notice (the free OSS
  reviews standing used up) under Run ID
  1eca5d0a-22c4-4f2c-9992-156ba4b9a77d
  in its labeled run-configuration line,
  with no review standing posted under
  it and its walkthrough still
  describing the closure diff up to
  d5f8d at Merge Risk Low; no new review
  and no new review comment at the final
  head's polls; the one review comment
  standing in its edited form at 1,950
  chars carrying the addressed-in-commit
  marker naming 2267088; body reads
  banked at every poll at 11,566 chars
  before the re-patch; hosted checks
  completed whole at seven runs (the
  gate check twice at success, CodeQL at
  success, CodeRabbit at neutral,
  Analyze for actions, python, and rust
  at success). Post-poll drift at the
  merge comment's hand: the shell stood
  edited once more at
  2026-12-02T10:44:12Z to 8,467 chars
  (its summary form re-settled after the
  body re-patch), banked whole at the
  post-landing poll. The merge comment
  7342922903 (12 chars, the text /trunk
  merge) stands posted at
  2026-12-02T10:44:55Z by the script
  that censuses first and asserts the
  target PR live before its POST. The
  Trunk queue landed the PR on its own
  at 2026-12-02T10:52:02Z. At the
  post-landing hand (poll tag landed1 in
  Round 22's scratch, every form banked
  whole): the Trunk note at its 113-char
  merged form (edited
  2026-12-02T10:52:05Z); the shell at
  its settled 8,467 chars; the merge
  comment banked whole; hosted checks at
  eight runs with the Trunk Merge Queue
  (main) run named as the eighth, the
  queue's own, completed whole (the gate
  check twice at success, CodeQL at
  success, CodeRabbit at neutral,
  Analyze for actions, python, and rust
  at success, the queue run at success),
  the eight runs standing confirmed at
  this read-back hand
  (pr39_checkruns22.json). The owner's
  landing comment 7862904711 (3,132
  chars, posted 2026-12-19T07:10:56Z)
  appends the completion record to the
  body and charges this round. The shell
  7342411908 stood edited once more at
  2026-12-02T10:44:12Z to its settled
  8,467 chars, after Round 22's body
  final form stood and before its merge
  comment posted at 10:44:55Z, the event
  standing in Round 22's gate report
  alone until this line. The Round 22
  build lane's session errored at
  2026-12-02T10:42:25Z, after the
  completion push and inside the body's
  re-patch window; a completion lane
  stood seated against it and closed
  unused when the original lane showed
  running, and the original lane
  finished the round; the event standing
  recorded in no text of Round 22 until
  this line. The gate's resolution in
  one line: the codespace gate never ran
  (one probe of unheard-build at
  2026-12-02T07:13:37Z refused with HTTP
  402 on the account billing
  disallowance in its banked words,
  uh22-scratch cs_probe22.log at 272
  bytes), both gates ran by the local
  build-slot fallback under flock and
  green whole (the base gate at
  uh22-scratch
  logs/gate-base22-local.log, its flock
  acquired at 2026-12-02T08:31:16Z,
  cargo test 33 passed and 0 failed, all
  exits 0, the base binary at sha256
  8ed5606c; the head gate at
  uh22-scratch
  logs/gate-head22-local.log, launch
  2026-12-02T10:05:30Z, the same
  figures, the head binary
  byte-identical), the base gate's first
  launch's completion delivery stands
  rejected as evidence in the round's
  record with its banks not standing on
  disk, and the round closed on hosted
  green on the exact head plus the three
  reviews under the fleet's
  Actions-first rule. The three verdicts
  stand: spec fidelity APPROVE with no
  findings; standards APPROVE WITHHELD
  on two Minors (the shell's post-poll
  re-render standing stated in the gate
  report alone, and the build lane's
  error and recovery standing stated in
  no text of the round, each charged to
  this read-back and stated above in its
  own line); red team APPROVE with no
  findings (its re-runs standing
  byte-identical on the hash-verified
  binary, UH-130's restated law verified
  at its boundary in nineteen fresh
  compositions with two agreeing
  uncelled shapes charged to this round
  at UH-147, battery23 attacked at
  eighteen shapes with no disagreement
  in substance and the shapes charged to
  this round at UH-147, the review's
  first execution window crossed by the
  volume's write fault with every
  verdict figure standing from its later
  healthy window, and the review
  interrupted by a runtime restart and
  completed from its banked checkpoints,
  as its report states). The intervening
  launch record stands at this hand:
  five commits stand on main past
  b14b0287, landed 2026-12-10 by the
  launch line (the compare banked at
  compare_launch23.json, ahead by five
  across 91 files): 34ca1eac (README
  first screen from a sample run, plus
  docs and examples, PR 30), 150e8279
  (Launch perfection v0.2.0: 3-OS
  portability, inspect and formats, MCP
  and HOL plugins, the WASM Obedience
  Lab), 5bc9fe8b (Packaging: the
  Homebrew formula for v0.2.0, PR 43),
  deab69bd (Release prep v0.2.1), and
  178c252c (Packaging: the Homebrew
  formula for v0.2.1, PR 45). They
  append Launch Wave items UH-138 to
  UH-143 to this CONTRACT (so this
  round's items stand from UH-144),
  rewrite Cargo.toml and README.md,
  modify src/cli.rs, src/helptext.rs,
  src/lib.rs, src/tapes.rs, and
  src/util.rs, add src/completions.rs,
  src/mcp.rs, and src/render.rs, add
  tests/test_ergonomics.rs and
  tests/test_mcp.rs, modify
  tests/test_scoring.rs, and modify
  .github/workflows/ci.yml. Item 3 of
  the storefront census stands PASSING
  in its settled form at this hand: the
  description sentence stands at 180
  chars, byte-identical in the
  repository description, the Cargo.toml
  description field, and the README's
  lede line (line 9), verified byte for
  byte at this hand (repo23.json,
  main_Cargo.toml.txt,
  main_README.md.txt). UH-54 stands
  settled by UH-138, which records the
  settlement in all three homes with the
  measurement-only lede carrying zero
  edit-proposal claims; it stands
  carried by name here as settled, not
  open, and not repaired by this round.
  UH-139's additive surfaces (score
  --format, score --fail-on-violations,
  inspect, completions, the top-level -V
  and --version) and UH-140's mcp
  surface stand outside the twin form;
  the regression at UH-145 measures what
  they changed in the standing families'
  figures and names each change to its
  wave. Round 22's charges stand
  discharged by UH-145 (the standing
  regression with the pairing
  re-verified), UH-146 (the gate),
  UH-147 (the celled splice boundary and
  argument shapes), UH-148 (the fresh
  surface), and UH-149 (the closure).

- UH-145. The standing regression stands
  re-run whole on the launch base, the
  pairing re-verified at this round's
  seating: the oracle copy against its
  API tree ffa48f27 (the Python final
  commit 03658d9) at 22 blobs with 0
  mismatches, and the base tree against
  live main's tree cd951702 at 109 blobs
  with 0 mismatches, the base tree
  itself extracted blob by blob from
  main 178c252c with every git id
  verified at 109 blobs with 0
  mismatches (the banks standing at
  pairing23.log and extract23.out in the
  lane's scratch). At the base build
  (the binary at sha256 23d668da, gated
  at UH-146): battery10 stands ALL PASS
  (its A2 at 235 rules, 24 tapes, 5,276
  events, 42,941 observations, and the
  8,181,065-byte document, its pid and
  entropy cells passing); battery11
  stands at 17 PASS with three FAILs
  (X989 and X990, the settled
  nested-splice write-refusal pair
  standing as the family's contracted
  posture, and W2, the closed-stream
  help cell, failing on the help bytes
  differing between the twins under the
  launch texts, its landing posture
  standing: the help lands on stdout at
  exit 0 on both arms, the bytes alone
  differing); batteries 12 to 19 stand
  at FAILURES: 0 in their standing
  forms; battery20 stands at 18 of 18
  with YX over 18 landed documents;
  battery21 stands at 31 of 31 with YX
  over 40; battery22 as it stood copied
  stands at 22 of 22 with WX over 20.
  battery23 as it stood copied measures
  the launch divergence exactly: its
  fifteen text cells FAIL (A1 to A13,
  A21, A22; FAILURES: 30, every failure
  a stdout or stderr byte difference,
  banked at logs/battery23-ascopied.log,
  6,509 bytes) while its six landing
  cells, its stdout cell A17, and its
  cross-check AX over 12 landed
  documents PASS, the twins agreeing in
  substance on every shape (exit codes,
  emptiness, and tree postures standing)
  and differing only in the argument
  texts themselves: the port's top help
  at 547 bytes and score help at 508
  bytes with its usage lines carrying
  the five subcommands and the score
  options, against the oracle's standing
  161 and 184 bytes. The differential
  stands at 15 cases, 134 steps, 18
  failures (logs/differential-base.log,
  8,786 bytes; DIFF_EXIT 1; the harness
  at sha256 110042d6 before and after
  the run, unmodified), its fourteen
  other sections standing ok and every
  one of the 18 failures standing in its
  help and parse errors section as a
  launch-text difference of the same
  form, the error lines themselves
  identical past the usage lines and
  choice lists. The oracle suite stands
  at 28 passed (logs/oracle-suite.log).
  The Quickstart capture stands at 1,687
  bytes, byte-identical to Round 22's
  banked capture (sha256 78c887b5bb);
  the comparison's README half stands
  retired by the launch README, which
  carries no json block of the old form,
  its first screen standing rewritten by
  34ca1eac and the launch waves, the
  launch line's own checked-in-examples
  check standing in its place in the
  gate's ergonomics suite. The
  divergence stands named to its wave:
  UH-139 rewrote the port's argument
  texts for its additive surfaces, and
  UH-138's preservation claim (the score
  path's default output byte-identical)
  stands measured true on every scoring
  family above, the texts standing
  outside that claim's scope. battery23
  stands re-baselined per arm and
  extended at UH-147, and battery11's W2
  stands carried as the closed-stream
  family's measured posture at the
  launch texts, its instrument
  unamended. The stage's events stand in
  UH-149 and in the PR body, each in its
  own clause: the split runner's session
  ended in a runtime drain window after
  battery23's second try and stood
  relaunched whole, its banked units
  standing ALREADY_BANKED at the
  relaunch, and the runner stood stopped
  by this lane after battery23's sixth
  deterministic failure on its text
  cells, battery10 and battery11 then
  run directly to their banked forms;
  the exits bank
  (logs/exits-split23.txt) carries the
  copied runner's SPLIT22 header label;
  the differential's first run stood cut
  short by a tool timeout after its
  third section and stands banked as
  logs/differential-base-try1-partial.log,
  no figure resting on it, its rerun
  standing whole. The head build's half
  of this regression stands charged to
  UH-149's completion form, the families
  standing to be re-run whole at the
  head build in their amended forms
  where UH-147 and UH-148 amend them.

- UH-146. The gate stands resolved in
  Round 21's fallback form. The
  codespace probe stands banked: one
  start attempt of
  unheard-build-gpwpqq576j7fwwg4 at
  2026-12-19T07:33:55Z
  (cs_probe23_instant.txt) refused at
  exit 1 with HTTP 402, the account
  billing disallowance standing in its
  banked words (cs_probe23.log, 272
  bytes), the same refusal as Rounds 21
  and 22; no second attempt stands made.
  Both gates therefore run by the local
  build-slot fallback. The base gate
  stands green whole
  (logs/gate-base23-local.log, 5,478
  bytes: launch and start
  2026-12-19T07:34:19Z, gate end
  07:37:57Z; cargo test 45 passed and 0
  failed in the 4 unit, 7 ergonomics, 2
  mcp, 26 scoring, 5 shapes, and 1 doc
  split, the count standing grown from
  Round 22's 33 under the launch waves
  (the ergonomics suite's 7 and the mcp
  suite's 2 standing new with UH-139's
  and UH-140's test files, the scoring
  suite at 26 against 24, and one doc
  test standing new); clippy
  --all-targets -D warnings at exit 0;
  fmt --check at exit 0; the base binary
  at 1,986,912 bytes, sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5).
  The gate script's flock line stands
  defective in the form copied from
  Round 22: the log's second line
  carries flock's bad-file-descriptor
  error and the base gate ran without
  the build slot held, the same
  defective line standing at the second
  line of Round 22's head gate log
  (uh22-scratch
  logs/gate-head22-local.log), where
  Round 22's texts describe that gate as
  run under flock; this round's head
  gate script stands corrected to the
  descriptor form before its run, and
  the base gate's figures stand on the
  completed run itself, verified on disk
  at this lane's hand. On the closure
  head's one review comment (4987206056,
  at this item's flock passage), which
  observes that the base gate did not
  hold the slot and charges a serialized
  base gate or an incompleteness
  statement: the base gate stands
  uncorrected as a slot matter and
  stands not re-run, its figures resting
  on the completed run itself, verified
  on disk at this lane's hand; the head
  gate's serialized run in the corrected
  form gates the same sources, the
  closure tree differing from the base
  tree in CONTRACT.md alone, so a second
  base run would measure nothing new;
  the observation stands adopted in this
  statement, the re-run stands not
  taken, and the reviewer stands not
  argued with on the PR. The head gate
  stands charged to UH-149's completion
  form: the closure tree gated whole by
  the same fallback in its corrected
  form, its binary standing to be
  compared byte for byte against the
  base binary, the regression's head
  half re-run at it, and every hosted
  run's standing stated exactly as it
  stands at each poll.

- UH-147. The Round 22 red team's two
  agreeing uncelled splice shapes and
  its eighteen agreeing argument shapes
  stand celled in the standing surfaces,
  each family contracted on fresh probes
  against this round's base binary.
  battery22 stands extended with W23 to
  W25 (contracted on probe22b.py, banked
  at probe22b.log, the twins agreeing on
  every probed shape): W23 cells the
  both-inputs-over precedence (both
  inputs over budget in one invocation
  in the red team's B5 composition, each
  spelling resolving through 41 splices)
  refusing at exit 1 with the
  no-such-rules-file line naming the
  rules spelling, the rules input
  reported first, its tree untouched;
  W24 cells the tapes-walk entry chain
  at 40 splices (the red team's K1
  composition) landing the control
  document at exit 0, the entry's chain
  not counted against either input
  spelling's budget and the tape read
  whole; W25 cells the same entry chain
  at 41 splices (the red team's K2
  composition) landing at exit 0 a
  document standing empty of the tape,
  the walk not reading the entry at 41
  splices, its tapes at zero read and
  zero scored with its observations
  empty, the split at the boundary
  standing stated here as the celling
  rule requires: at 40 the entry's chain
  is not counted and the tape is read,
  at 41 the tape is not read at all. The
  extended battery22 stands pre-checked
  whole against the base binary at 25 of
  25 with WX over 22 landed documents
  (logs/battery22-extended-precheck.log,
  470 bytes). battery23 stands
  re-baselined per arm (UH-145) and
  extended with A23 to A40 celling the
  red team's eighteen argument shapes in
  their G order (contracted on
  probe23b.py, banked at probe23b.log,
  and probe23c.py, banked at
  probe23c.log; the arms agreeing in
  substance on every shape, the
  text-bearing shapes carrying each
  arm's own texts): A23, A24, and A25
  the abbreviation spellings landing
  out.json; A26 and A27 the empty equals
  values running in stdout mode; A28 the
  separator then an extra positional
  refusing at exit 2 in the per-arm
  form; A29 the trailing separator
  running in stdout mode; A30 the
  separator standing first inside score
  refusing at exit 1 on both arms, the
  rules spelling -o read as a path and
  not found; A31 the flag-like option
  value refusing at exit 2 in the
  per-arm form; A32 the mixed repeat
  landing only its last name, two.json;
  A33 the repeat with its last value
  missing refusing at exit 2 in the
  per-arm form; A34 the help with an
  extra positional standing printing the
  help at exit 0 in the per-arm form;
  A35 the separator standing first at
  the top level refusing at exit 2 in
  the per-arm form; A36 the separator
  between the positionals running in
  stdout mode; A37 the equals-carrying
  value landing a file named =out.json;
  A38 the short repeat with its last
  value missing refusing at exit 2 in
  the per-arm form; A39 the extra
  positional after the option refusing
  at exit 2 in the per-arm form; A40 the
  help before a missing option value
  printing the help at exit 0 in the
  per-arm form. The extended battery23
  stands pre-checked whole against the
  base binary at 40 of 40 with AX over
  22 landed documents
  (logs/battery23-rebased-precheck.log,
  836 bytes). Both families stand re-run
  whole, gated, at both builds in their
  extended forms: at the base build
  battery22 at 25 of 25 with WX over 22
  (logs/battery22-extended-precheck.log,
  470 bytes, the family's base run
  standing as the banked pre-check, run
  whole against the gated base binary)
  and battery23 at 40 of 40 with AX over
  22
  (logs/battery23-rebased-precheck.log,
  836 bytes); at the head build
  battery22 at 25 of 25 with WX over 22
  (logs/battery22-head.log, 470 bytes)
  and battery23 at 40 of 40 with AX over
  22 (logs/battery23-head.log, 836
  bytes), each unit standing SUCCESS at
  try 1 in the head runner's accounting
  (logs/exits-split23-head.txt, 1,591
  bytes).

- UH-148. A fresh surface stands
  measured: battery24, the
  terminal-width surface (proposed in
  the lane's progress.md before any
  probe ran, its drafted cells C1 to C18
  standing amended on the probes'
  evidence as recorded there: the
  missing-positional cell split at 60
  and at 40, and a top-help cell at 200
  added, the family standing at nineteen
  cells with its cross-check). The
  surface: the score CLI's help and
  error texts under a varied COLUMNS
  (unset, 80, 120, 60, 40, 200, 0, and a
  non-numeric spelling) across the
  top-level help, the score help, the
  no-arguments error, the
  unknown-subcommand error, the
  missing-positional error, and a
  landing control. No prior family
  celled the width axis: UH-24 records
  the port's argparse behaviour pinned
  at 80 columns as a statement, and
  battery23 cells the texts at the
  standing width alone. The family
  stands contracted on the exploratory
  probe's evidence (probe24.py, banked
  at probe24.log): the port's texts
  stand byte-identical at every width on
  the axis, its pins standing written in
  its source and the COLUMNS variable
  never consulted; the oracle's texts
  stand byte-identical at every width
  except 40, where its argparse rewraps
  three of the five shapes (the top help
  at 189 bytes, the score help at 217
  bytes, the missing-positional error at
  144 bytes, each celled in its wrapped
  form at C5, C8, and C14), the
  no-arguments and unknown-subcommand
  errors standing unchanged at 40, their
  lines fitting the narrower width; the
  landing documents stand
  width-invariant on both arms, the
  cross-check CX holding each arm's
  document byte-identical across the
  landing widths (40 and 200) and the
  two arms' documents equal under the
  standing version-line strip. The text
  cells assert each arm's own pinned
  bytes at the cell's width (the port's
  pins and the oracle's standing pins
  standing as battery23's re-baselined
  constants, the wrapped oracle pins
  standing in battery24 itself). The
  family stands re-run whole, gated, at
  both builds: at the base build at 19
  of 19 with CX
  (logs/battery24-precheck.log, 423
  bytes) and at the head build at 19 of
  19 with CX (logs/battery24-head.log,
  423 bytes), FAILURES: 0 at each build.

- UH-149. Round 23 stands closed on main
  at 23 of 100 when the queue lands this
  branch. This item's account scopes to
  the completion head: it states the
  chain whole, both heads' step 0 as
  they stand at this head's polls, the
  gate whole, the regression whole at
  both builds, and the events standing
  at this head, and it charges nothing
  past the merge comment at the lane's
  gate. The chain stands at three
  commits as a count: slice
  02b03b237ecdcad53617596e20e85869df32630e
  at tree
  ec8f58a6c58da56a61d96c56474985625a6533eb
  on main
  178c252c2180e06387a63ac8a0ced2937df9a49c,
  carrying UH-144 to UH-148; closure
  dbbd5f6e8b112e8d5ada31ad3d95dfa075aeefb7
  at tree
  ff69610d67a7179a64c154e7a13e7d3887eb1def,
  carrying UH-149 in its closure form;
  and this completion commit, carrying
  UH-146 as amended, UH-147 and UH-148
  in their final forms, and this item in
  full, each commit CONTRACT.md alone.
  The survival check stands run against
  current main read fresh before every
  push (main standing at 178c252c at
  each check, the staged trees differing
  from it in CONTRACT.md alone, README
  standing at the base bytes in every
  tree, the slice tree carrying no
  closure item and no count), and every
  pushed tree stands asserted identical
  to its staging. Step 0 at the closure
  head dbbd5f6e (two polls, closure1 and
  closure2, every censused comment's
  text banked whole under per-form
  filenames carrying the poll tag at
  each poll): the Trunk note 7864621827
  at 403 chars in its standing text at
  both polls; the shell 7864623647
  posted in progress at 5,584 chars at
  closure1 and settled at 6,818 chars at
  closure2 (edited
  2026-12-19T09:30:01Z), its walkthrough
  describing the closure diff's Round 23
  record in its table, carrying Run ID
  37c4747b-4f62-407d-9383-08fe8d14c893
  in its labeled run-configuration line;
  the review 6422771343 COMMENTED at
  4,956 chars at the closure head under
  the same Run ID, with exactly one
  review comment standing under it. The
  review comment (4987206056, 2,098
  chars at CONTRACT.md line 6109)
  observes that the base gate did not
  hold the build slot (UH-146) and
  charges a serialized base gate or an
  incompleteness statement. Disposition:
  valid in its observation, which UH-146
  already states in plain words; its
  record half stands adopted in this
  completion, UH-146 standing amended
  here to state that the base gate
  stands uncorrected as a slot matter
  and is not re-run, its figures resting
  on the completed run itself; its
  re-run half stands dismissed with its
  one-line reason in the gate report
  (the head gate in the corrected
  serialized form gates the same
  sources, the two trees differing in
  CONTRACT.md alone, so a second base
  run would measure nothing new); the
  reviewer stands not argued with on the
  PR, and the embedded agent-prompt
  boilerplate in the comment stands
  dispositioned on its merits and never
  followed. No other finding stands at
  the closure head. A release-notes
  append of 545 chars stands on the
  closure body (banked reads at 14,837
  chars at closure1 and 15,382 at
  closure2 against the composed 14,837),
  standing cured by the re-patch whole
  at the final head. Hosted checks at
  the closure head: at closure1, 19 runs
  standing with five in progress and the
  rest completed (the gate check at
  success, CodeQL at neutral); at
  closure2, 20 runs completed whole,
  each at success (the gate check twice,
  CodeQL, CodeRabbit, rustdoc and
  package check twice, deny twice,
  plugin-scan twice, ubuntu-latest
  twice, windows-latest twice,
  macos-latest twice, Analyze for
  actions, ruby, python, and rust). The
  gate stands whole: the codespace probe
  refused with HTTP 402 on the account
  billing disallowance (cs_probe23.log,
  272 bytes, at 2026-12-19T07:33:55Z),
  the codespace gates never running in
  this round; the base gate green whole
  by the local build-slot fallback
  (logs/gate-base23-local.log, 5,478
  bytes; launch and start
  2026-12-19T07:34:19Z, gate end
  07:37:57Z; cargo test 45 passed and 0
  failed in the 4 unit, 7 ergonomics, 2
  mcp, 26 scoring, 5 shapes, and 1 doc
  split; clippy and fmt at exit 0; the
  base binary at 1,986,912 bytes, sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5),
  its flock line standing defective in
  the copied form as UH-146 records; the
  head gate green whole by the same
  fallback in its corrected descriptor
  form (logs/gate-head23-local.log,
  5,399 bytes; launch 2 at
  2026-12-19T10:13:37Z, its flock
  acquired at 10:26:28Z after a queue of
  about thirteen minutes, gate end
  10:30:21Z; the same figures in the
  same split, all exits 0; the head
  binary byte-identical to the base
  binary at 1,986,912 bytes and sha256
  23d668da), its first standing launch
  (2026-12-19T09:43:19Z, its log banked
  at logs/gate-head23-local-launch1.log,
  46 bytes) standing killed while queued
  by the service restart at about 10:12Z
  with no stage run, and an earlier
  launch attempt's background job
  standing lost with its launching
  session before the gate script stood
  running, the instant of that attempt
  standing at
  gate_head_local_instant.txt
  (2026-12-19T09:33:10Z) with no gate
  log standing from it. The regression
  stands whole at both builds: at the
  base build as UH-145 records it
  (battery10 ALL PASS at the standing
  scale figures; battery11 at 17 PASS
  with W2, X989, and X990 failing;
  batteries 12 to 22 as copied at
  FAILURES: 0 in their standing forms;
  battery23 as copied failing its
  fifteen text cells alone; the oracle
  suite at 28 passed; the differential
  at 15 cases, 134 steps, 18 failures in
  its help and parse errors section; the
  Quickstart capture at 1,687 bytes
  byte-identical to Round 22's banked
  capture); at the head build (the head
  runner's accounting at
  logs/exits-split23-head.txt, 1,591
  bytes, every unit SUCCESS at try 1)
  battery10 ALL PASS
  (logs/battery10-head.log, 601 bytes),
  battery11 at 17 PASS with W2, X989,
  and X990 failing
  (logs/battery11-head.log, 2,114
  bytes), batteries 12 to 21 at
  FAILURES: 0 in their standing forms,
  battery22 in its extended form at 25
  of 25 with WX over 22
  (logs/battery22-head.log, 470 bytes),
  battery23 in its re-baselined and
  extended form at 40 of 40 with AX over
  22 (logs/battery23-head.log, 836
  bytes), battery24 at 19 of 19 with CX
  (logs/battery24-head.log, 423 bytes),
  the differential at 15 cases, 134
  steps, 18 failures in the same section
  (logs/differential-head.log, 8,786
  bytes; DIFF_EXIT 1; the harness at
  sha256 110042d6 before and after), and
  the Quickstart capture at the head
  tree at 1,687 bytes byte-identical to
  the base capture
  (logs/quickstart23.log). The
  environmental events of the round
  stand as follows, each in its own
  clause. Five launch landings stand on
  main past Round 22's squash (34ca1eac,
  150e8279, 5bc9fe8b, deab69bd, and
  178c252c, landed 2026-12-10 by the
  launch line), appending UH-138 to
  UH-143 to this CONTRACT, settling
  UH-54, rewriting the README and
  Cargo.toml, and moving the round's
  base to 178c252c, as UH-144 records.
  The codespace start probe stood
  refused on the account billing
  disallowance, as UH-146 records. The
  base gate's flock line stood defective
  in the form copied from Round 22 and
  the base gate ran without the build
  slot held, the same defective line
  standing at the second line of Round
  22's head gate log, where Round 22's
  texts describe that gate as run under
  flock; the head gate's script stands
  corrected to the descriptor form, its
  form verified by a hold test before
  its standing launches. The head gate's
  first launch attempt's background job
  stood lost with its launching session;
  its first standing launch stood killed
  while queued by the service restart at
  about 2026-12-19T10:12Z; its second
  launch queued about thirteen minutes
  behind the build slot's standing queue
  and ran green whole. The split
  runner's session ended in a runtime
  drain window after battery23's second
  try and stood relaunched whole, its
  banked units standing ALREADY_BANKED
  at the relaunch, and the runner stood
  stopped by this lane after battery23's
  sixth deterministic failure on its
  text cells, battery10 and battery11
  then run directly to their banked
  forms; the exits bank carries the
  copied runner's SPLIT22 header label.
  battery11's first direct run and the
  differential's first run each stood
  cut short by a tool timeout (the
  differential's partial banked at
  logs/differential-base-try1-partial.log,
  no figure resting on it; battery11's
  standing log from its detached rerun),
  and the base extraction's first run
  stood cut short by a tool timeout at
  72 of 109 blobs and stood re-run whole
  in the background. The closure push's
  first attempt stood cut short by a
  tool timeout after its survival check
  and stood re-pushed whole after remote
  state stood read clean (no branch ref
  and no closure tree standing). The
  launch divergence stands measured, not
  repaired: battery23 as copied failing
  its fifteen text cells on the launch
  argument texts alone, battery11's W2
  failing on the help bytes, and the
  differential's help and parse errors
  section failing on the same texts at
  both builds, each named to UH-139 at
  UH-145, the scoring path standing
  preserved whole on every scoring
  family at both builds. The negatives
  stand in full: the codespace gates
  never ran in this round, the probe's
  refusal standing banked, and no figure
  in this round rests on a codespace
  run; item 3 of the storefront census
  stands PASSING in its settled 180-char
  form, verified at this round's seating
  and not repaired; UH-54 stands settled
  by UH-138 and stands carried by name,
  not repaired and not open; no README
  change rides this round; the lane
  merges nothing, its one outward act at
  its gate standing as the single /trunk
  merge comment posted by the script
  that censuses first and asserts the
  target PR live before its POST.

## Round 24. The PR 48 read-back in the remedy's form, the standing regression, the gate, the celled parse and width boundaries, the output-format surface, the closure

- UH-150. Read-back of PR 48, discharged
  at this round's first hand through the
  API (fetch_readback24.py, banked at
  fetch_readback24.out): the chain of
  three commits, each CONTRACT.md alone
  on main 178c252c (slice 02b03b23 at
  tree ec8f58a6, closure dbbd5f6e at
  tree ff69610d, completion 21ffb175 at
  tree 7b5945ca); the landing squash
  8650abf71f79e15dc52cc07b9a6bb00f653625db
  at tree
  7b5945ca99e712a0a98992293ba17007212b7ead,
  merged 2026-12-19T11:17:49Z, its
  single parent 178c252c. Every censused
  form stands banked whole at this hand
  under per-form readback filenames and
  byte-equal to Round 23's landed banks
  and to its red team's rt banks, each
  comparison standing true in the
  read-back bank: the Trunk note
  7864621827 at its 227-char merged
  form; the shell 7864623647 at its
  settled 11,600-char form, the
  post-final2 edit to 11,600 chars
  standing as Round 23's gate report
  carries it, the live comment's updated
  stamp at 2026-12-19T11:08:06Z; merge
  comment 7865908204 at 12 chars, posted
  2026-12-19T11:08:54Z; the one review
  6422771343, COMMENTED at 4,956 chars
  under the closure head's run
  configuration, with its one review
  comment 4987206056 in its edited form
  at 2,129 chars carrying the
  addressed-in-commit marker naming
  21ffb17; the finding's two-half
  disposition (the record half adopted
  in UH-146's completion amendment,
  confined in that commit; the re-run
  half dismissed with its one-line
  reason standing in Round 23's gate
  report, the head gate in the corrected
  serialized form gating the same
  sources, the two trees differing in
  CONTRACT.md alone, so a second base
  run would measure nothing new; the
  comment's embedded agent-prompt
  boilerplate dispositioned on its
  merits against the CONTRACT text and
  never followed); the 545-char
  release-notes append on the closure
  body, cured by the re-patch whole;
  hosted runs at twenty at each head,
  all success, and twenty-one at the
  post-landing hand, all completed
  success, the Trunk Merge Queue (main)
  run named as the twenty-first; the
  owner completion record at body 33,017
  chars, the final body standing as its
  prefix, with landing comment
  7867007662 at 4,038 chars as it stands
  live. The base correction and the five
  launch landings stand as Round 23's
  record states them: the charge to
  Round 23 named main at b14b0287 with
  its items from UH-138, and live main
  stood at 178c252c on five launch
  landings of 2026-12-10 (34ca1eac,
  150e8279, 5bc9fe8b, deab69bd, and
  178c252c) appending UH-138 to UH-143,
  settling UH-54 by UH-138, and
  re-settling item 3 of the storefront
  census in its 180-char form, so Round
  23's items stood from UH-144 on base
  178c252c. The gate's resolution in one
  line: the codespace route stood
  refused at Round 23's single banked
  probe on the HTTP 402 billing
  disallowance (cs_probe23.log, 272
  bytes, in the Round 23 scratch), so
  both of Round 23's gates ran by the
  local build-slot fallback, green
  whole, the base gate running without
  the build slot held on the copied
  script's defective flock line and the
  head gate in the corrected descriptor
  form, the two builds' binaries
  byte-identical at sha256 23d668da. The
  three verdicts, one line each: spec
  APPROVE, no findings; standards
  APPROVE WITHHELD, two Minors (two of
  UH-149's four tool-timeout cuts
  standing in no clause of the body;
  UH-149's scoping sentence standing
  wider than its item), both standing
  charged to this round's read-back and
  discharged by the two lines below; red
  team APPROVE WITHHELD, two Minors (the
  differential's --=x step diverging in
  parse behaviour against UH-145's
  uniformity claim; UH-148's width law
  unscoped at the sub-59 boundary), both
  standing charged to this round and
  taken up at UH-153. One-line
  statement, standing in Round 23's
  UH-149 alone until this line:
  battery11's first direct run and the
  base extraction's first run, each cut
  short by a tool timeout (the
  extraction at 72 of 109 blobs) and
  re-run whole, stand recorded in no
  clause of Round 23's body, and stand
  here in their own line as charged.
  One-line statement, standing in Round
  23's UH-149 alone until this line:
  UH-149's scoping sentence claimed the
  accounts of both heads where its item
  states the closure head's step 0
  alone, the final head's account
  standing in the body's UH-149 bullet
  and in Round 23's gate report, and the
  sentence stands corrected here in its
  own line as charged. UH-145's
  uniformity claim stands corrected in
  this item's own terms: the claim that
  the differential section's error lines
  stand identical across the arms past
  the usage lines and choice lists does
  not hold for the --=x step, the oracle
  refusing with its argument -h/--help
  ignored explicit argument words and
  the port with its following arguments
  are required words, the exit codes
  agreeing at 2 and no scoring path
  touched; the shape stands celled at
  UH-153. Item 3 of the storefront
  census stands PASSING in its settled
  form at this hand, the 180-char
  sentence byte-identical in its three
  homes (the repository description, the
  Cargo.toml description field, and the
  README's lede at line 9), carried by
  this round, not repaired. UH-54 stands
  SETTLED by UH-138, carried by name as
  settled, not open, and not repaired by
  this round.

- UH-151. Standing regression, run whole
  at the base build in the CONTRACT's
  contracted forms, the pairing
  re-verified at this hand
  (verify_pairing24.py, banked at
  pairing24.log: the oracle copy at 22
  blobs against its API tree ffa48f27, 0
  mismatches; the base tree at 109 blobs
  against live main's tree 7b5945ca, 0
  mismatches; the base tree standing
  extracted blob by blob with every git
  id verified, extract24.out): battery10
  ALL PASS (235 rules, 24 tapes, 5,276
  events, 42,941 observations,
  8,181,065-byte document); battery11 at
  17 PASS with X989 and X990 failing as
  the settled pair and W2 failing on the
  launch help bytes; batteries 12 to 19
  whole, FAILURES: 0 each; battery20 at
  18 of 18 over 18 landed documents;
  battery21 at 31 of 31 over 40;
  battery22 in its extended form at 33
  of 33 with WX over 22 and battery23 in
  its extended form at 43 of 43 with AX
  over 22, their extensions standing at
  UH-153; battery24 in its standing form
  at 19 of 19 with CX, its extended form
  standing pre-checked whole at 77 of 77
  at UH-153; battery23 in its Round 22
  form failing its fifteen text cells
  alone (FAILURES: 30, every failure a
  text-byte difference) while its
  landing cells, stdout cell, and
  cross-check pass; the oracle suite at
  28 passed; the differential at 15
  cases, 134 steps, 18 failures, every
  failure in its help and parse errors
  section as a launch-text difference,
  the harness unmodified at sha256
  110042d6 banked before and after the
  run; the Quickstart capture at the
  base tree at 1,687 bytes,
  byte-identical to Round 23's banked
  capture, its README half standing
  retired by the launch README; the head
  half of the regression stands charged
  to the completion. The launch
  divergence stands named to UH-139,
  which rewrote the port's argument
  texts for its additive surfaces:
  battery23 in its Round 22 form failing
  its fifteen text cells on the launch
  argument texts alone, battery11's W2
  failing on the help bytes, and the
  differential's help and parse errors
  section failing on the same texts,
  each standing measured at this round's
  base build exactly as at Round 23's,
  and repaired nowhere in this round;
  UH-138's scoring-preservation claim
  stands measured true on every scoring
  family, the differential's remaining
  fourteen sections standing ok whole.

- UH-152. The gate. The codespace route
  stands refused at this round's single
  banked probe (cs_probe24.sh, run once
  at 2026-12-19T12:46:02Z, exit 1,
  cs_probe24.log at 286 bytes) on the
  HTTP 402 billing disallowance in its
  banked words, so the codespace gates
  never ran and that stands as the
  round's stated limitation; both gates
  ran by the local build-slot fallback
  in the standing form, green whole. The
  gate scripts stand written in the
  corrected descriptor form (descriptor
  200 opened on the lock file, flock -x
  200; gate_base_local24.sh and
  gate_head_local24.sh), read against
  the working form at this hand before
  the first run, and the form stands
  verified by hold test in two runs: the
  first chain (flock_hold_test24.sh)
  banked its first pass (a second
  attempt in the same form refused while
  the lock stood held;
  flock_hold_test24.log, 67 bytes)
  before this lane killed the chain at
  2026-12-19T13:13Z after twenty-six
  minutes queued behind the fleet's
  gates and restructured the run to a
  single acquisition
  (gate_base_run24.sh, the wrapper
  taking the slot once in the scripts'
  own form, proving the form inside its
  own hold, running the gate under the
  held slot through the scripts'
  UH24_LOCK_HELD guard, releasing, and
  proving the form again from outside);
  the restructured run's first launch
  stood killed by the service restart at
  about 2026-12-19T14:16Z while queued,
  its start line banked alone
  (flock_hold_test24b_launch1.log, 43
  bytes); its second launch acquired at
  2026-12-19T14:17:16Z with both passes
  standing (flock_hold_test24b.log, 260
  bytes), its gate attempt failing at
  exit 127 on every stage, cargo
  standing off the post-restart PATH
  (logs/gate-base24-local-attempt1.log,
  640 bytes); the PATH line stands added
  to both gate scripts, and the third
  launch acquired at
  2026-12-19T14:18:10Z with both passes
  standing (flock_hold_test24c.log, 260
  bytes: a second attempt in the same
  form refused while the slot stood held
  by the wrapper itself, and a fresh
  attempt acquiring after release). The
  base gate ran under the held slot on
  the base tree, green whole (gate start
  2026-12-19T14:18:10Z, end 14:21:10Z;
  cargo test 45 passed and 0 failed in
  the 4 unit, 7 ergonomics, 2 mcp, 26
  scoring, 5 shapes, and 1 doc split;
  TEST_EXIT 0, CLIPPY_EXIT 0, FMT_EXIT
  0; the base binary at 1,986,912 bytes,
  sha256 23d668da, byte-identical to
  Round 23's builds;
  logs/gate-base24-local.log, 5,170
  bytes). The head gate ran standalone
  under the head script's own flock
  lines on the closure tree, green whole
  (gate start 2026-12-19T16:01:11Z, end
  16:05:24Z; cargo test 45 passed and 0
  failed in the same split; TEST_EXIT 0,
  CLIPPY_EXIT 0, FMT_EXIT 0; the head
  binary at 1,986,912 bytes, sha256
  23d668da, byte-identical to the base
  build's; logs/gate-head24-local.log,
  5,170 bytes). This item's account
  stands on the banks it names, at the
  sizes stated: cs_probe24.log (286
  bytes), flock_hold_test24.log (67
  bytes), flock_hold_test24b_launch1.log
  (43 bytes), flock_hold_test24b.log
  (260 bytes), flock_hold_test24c.log
  (260 bytes),
  logs/gate-base24-local-attempt1.log
  (640 bytes),
  logs/gate-base24-local.log (5,170
  bytes), and logs/gate-head24-local.log
  (5,170 bytes).

- UH-153. Celling of the Round 23 red
  team's uncelled shapes
  (rt_attack23.out in the Round 23
  reviews), each family contracted on
  fresh probes against this round's base
  binary, pre-checked whole at the base
  build, and run gated at both builds.
  battery22 stands extended at W26 to
  W33 (probe22c.py, banked at
  probe22c.log, the twins agreeing on
  every probed shape, the probe's bytes
  agreeing with Part B's own record):
  W26 the both-inputs composition split
  at forty-two splices on the rules side
  against forty-one on the tapes side
  and W27 the split reversed, each
  refusing at exit 1 with the
  no-such-rules-file line naming the
  rules spelling, the rules input
  reported first; W28 the head-form
  both-over composition, each input
  spelled through forty-one direct
  splices, refusing at exit 1 with the
  line naming s0; W29 and W30 the walk's
  entry chain at forty-two and
  forty-five splices, each landing a
  document standing empty of the tape in
  W25's parsed form; W31 the entry chain
  at forty-one splices with a plain
  companion entry, landing a document
  reading the companion alone at one
  read, one scored, and one observation;
  W32 the entry chain at forty-one
  splices with the tapes argument itself
  spelled through one splice, landing a
  document standing empty of the tape;
  W33 the entry chain at forty splices
  with a plain companion entry, landing
  a document reading both entries at two
  read, two scored, and two
  observations; the family at 33 of 33
  with WX over 22 at both builds
  (logs/battery22.log and
  logs/battery22-head.log, 636 bytes
  each). battery23 stands extended at
  A41 to A43 (probe23d.py, banked at
  probe23d.log, the probe's bytes
  agreeing byte for byte with Part A's
  own record): A41 the top-level --=x
  and A42 its spelling --=, each a parse
  cell at exit 2 in the per-arm form,
  the port's usage line standing at its
  launch parse form naming the five
  subcommands and the oracle's error
  line carrying its ignored explicit
  argument words against the port's
  following arguments are required
  words; A43 the score --=x list form,
  its usage line standing at the port's
  launch parse form for the score
  surface and its ambiguous-option line
  carrying each arm's own option list;
  the family's docstring stands amended
  in its extension note, the
  re-baselining sentence's uniformity
  claim standing corrected there with
  A41 and A42 as the measured exception,
  and the correction standing in
  UH-150's own terms; the family at 43
  of 43 with AX over 22 at both builds
  (logs/battery23.log and
  logs/battery23-head.log, 905 bytes
  each). battery24 stands extended at
  C20 to C77 (probe24b.py, probe24d.py,
  and probe24c.py, banked at
  probe24b.log, probe24d.log, and
  probe24c.log, the probed byte forms
  banked under widthforms24/, the grid
  covering every width from 1 to 59 for
  the five shapes, the four spellings
  that read as 40, and the terminal
  postures at widths 25, 30, 40, and
  120), carrying rt_attack23.out Part C
  by name: the oracle's pin boundaries
  stand per shape (the score help at its
  pin at 57 and rewrapping at 56; the
  top help at its pin at 47 and
  rewrapping at 46; the
  missing-positional at its pin at 51
  with its width-40 form standing across
  39 to 50; the no-arguments and
  unknown-subcommand errors at their
  pins at 33 and rewrapping at 32), each
  shape celled at its pin-side boundary
  width and its first wrapped width, at
  the width-40 plateau forms, at a
  measured grid of the deeper forms (the
  score help at 51, 50, 38, 30, 25, 20,
  and 10; the top help at 41, 37, 30,
  25, 20, and 10; the missing-positional
  at 38, 33, 28, 20, and 10; the two
  error shapes at 27 and 10), at the
  spellings (the top help under all four
  spellings, each taking the width-40
  form; the score help and the
  missing-positional under the signed
  spelling; the two error shapes under
  the space-padded spelling standing at
  their pins), and at the terminal
  postures (the wrapped shapes at
  terminal width 40 with COLUMNS unset
  taking their width-40 forms; the
  wrapped shapes at terminal widths 30
  and 25 taking the forms the pipe grid
  measures at those widths; the score
  help at terminal width 120 at its pin;
  COLUMNS governing where it stands set,
  at 120 over terminal width 40 and at
  40 over terminal width 100; the
  terminal's width governing the
  fallback at COLUMNS 0 and non-numeric
  over terminal width 40), the port
  standing at its pinned bytes in every
  cell; the family at 19 of 19 in its
  standing form at both builds in the
  splits and at 77 of 77 with CX in its
  extended form at the base build's
  pre-check
  (logs/battery24-extended-precheck.log,
  1,722 bytes) and at the head build
  (logs/battery24-head.log, 1,722
  bytes). UH-148's law sentence stands
  restated by this item in its bounded
  form: the port's texts stand
  byte-identical at every width,
  spelling, and terminal posture; the
  oracle's texts stand at their pins at
  and above each shape's stated boundary
  and rewrap below it in the forms this
  item cells and the probes bank whole.

- UH-154. Fresh surface: battery25, the
  output-format surface, proposed in
  progress.md before any probe ran and
  contracted on the exploratory probe
  (probe25.py, banked at probe25.log,
  the port's renderings banked under
  formatforms25/), pre-checked whole at
  the base build at 11 of 11 with FX
  (logs/battery25-precheck.log, 127
  bytes) and run gated at the head build
  at 11 of 11 with FX
  (logs/battery25-head.log, 127 bytes).
  The surface is UH-139's additive score
  surface (score --format
  {json,table,markdown,github} and score
  --fail-on-violations), standing
  outside the regression's twin families
  by UH-144's scoping; the oracle
  carries neither option, so the family
  cells the port's renderings as pins on
  battery20's fixture cells and the
  oracle's refusal of the options in its
  own per-arm form. The format axis
  renders on the port in stdout mode at
  1,687 bytes (json, the standing
  document), 1,040 bytes (table), 943
  bytes (markdown), and 244 bytes
  (github); the table rendering in the
  -o landing form lands whole at the
  same bytes; the equals spelling of the
  github rendering stands byte-equal to
  its separate form; the bogus format
  value draws the port's invalid-choice
  refusal at exit 2, its line naming the
  four formats; the fail-on-violations
  posture exits 3 with the document
  standing on stdout whole on the
  synthetic fixture (one violation
  standing in its document) and on the
  violating pair (the required-tool rule
  alone, its document at 589 bytes),
  exits 0 on the clean pair (the
  prohibit-tool rule alone, its document
  at 415 bytes), and exits 3 in the
  table form on the violating pair (the
  rendering at 585 bytes); the oracle
  refuses every cell's options at exit 2
  with its unrecognized-arguments line
  naming the option spellings as given,
  under its standing top usage; the
  cross-check FX holds the json
  rendering equal to the plain score's
  stdout document on the port's arm and
  the landing and equals forms equal to
  their stdout renderings.

- UH-155. Closure. The CONTRACT records
  24 of 100; no README change rides this
  round, and CONTRACT.md alone changes
  in every commit of the chain of three
  (slice, closure, completion). This
  item's account of the round's step 0
  stands scoped to the closure head,
  whose account stands complete in it;
  the final head's step 0 account stands
  in the body's UH-155 bullet and in the
  gate report, and the post-landing
  hands stand charged to the owner's
  read-back. Step 0 at the closure head,
  three polls: the Trunk note 7869482251
  at 403 chars at each poll; the shell
  7869484460 at 5,584 chars at the first
  poll, still rendering, settled at
  11,000 chars at the second and third,
  its settled form carrying Run ID
  eb9b8caf-f79c-467c-b081-c21e3897968e
  on its labeled run-configuration line
  and its review-availability note
  recording the included allowance
  standing consumed; the body at 16,269
  chars as composed at the first poll,
  no append standing on it at that hand,
  and at 16,792 chars at the second and
  third with the 523-char release-notes
  append standing on it (banked at
  prbody24_closure2.txt), the append
  cured by the re-patch whole at the
  final head; no review and no review
  comment stood at this head at any
  poll, so no finding stands for
  disposition here and no dismissal
  stands owed; hosted runs at twenty at
  this head, all completed success at
  the second and third polls, CodeQL
  completed success among them. The head
  gate ran green whole in the local
  build-slot fallback's standalone form
  (UH-152 in its final form: gate start
  2026-12-19T16:01:11Z, end 16:05:24Z,
  cargo test 45 passed and 0 failed, the
  head binary byte-identical to the base
  build's at sha256 23d668da). The
  regression's head half stands whole:
  battery10-head ALL PASS;
  battery11-head at 17 PASS with X989
  and X990 failing as the settled pair
  and W2 failing on the launch help
  bytes; batteries 12 to 19-head whole,
  FAILURES: 0 each; battery20-head at 18
  of 18; battery21-head at 31 of 31;
  battery22-head at 33 of 33 with WX and
  battery23-head at 43 of 43 with AX in
  their extended forms; battery24-head
  at 77 of 77 with CX in its extended
  form; battery25-head at 11 of 11 with
  FX; battery23 in its Round 22 form at
  the head build failing its fifteen
  text cells alone (FAILURES: 30); the
  differential at the head build at 15
  cases, 134 steps, 18 failures, every
  failure in its help and parse errors
  section, the harness unmodified at
  sha256 110042d6 banked before and
  after; the Quickstart capture at the
  head tree at 1,687 bytes,
  byte-identical to the base capture and
  to Round 23's banked capture. The
  environmental events of the round
  stand as follows, each in its own
  clause. The first hold-test chain
  stood queued for the build slot behind
  the fleet's gates for twenty-six
  minutes, its first pass standing
  banked, and this lane killed it and
  restructured the gate run to a single
  acquisition, as UH-152 records. The
  restructured run's first launch stood
  killed by the service restart at about
  2026-12-19T14:16Z while queued for the
  slot, its start line banked alone, no
  gate stage having run. The
  restructured run's second launch
  acquired the slot and its gate attempt
  failed at exit 127 on every stage,
  cargo standing off the post-restart
  PATH, the failed attempt banked whole;
  the PATH line stands added to both
  gate scripts and the third launch ran
  the base gate green whole. battery11's
  first split try failed on a module
  this lane had not copied
  (battery10_copy, imported by
  battery11's J1 cell); the module
  stands copied from Round 23's scratch
  and battery11's second try stands
  SUCCESS in the exits file, its
  contracted failures standing as
  contracted. The differential's first
  base run stood cut short by a tool
  timeout after its rules shapes and
  scoring section, banked as a partial
  at 8,420 bytes, and stands re-run
  whole detached with its figures
  standing in UH-151. battery24's first
  extended pre-check log stood
  interleaved by a duplicate launch of
  the same run and stands superseded by
  the clean re-run's log, the
  interleaved bank standing renamed in
  the scratch. The head chain's first
  launch stood killed by the service
  restart at about 2026-12-19T16:16Z
  during the head split's battery24
  unit, that unit's log standing empty
  at the kill; the split stood
  relaunched with its banked units
  standing ALREADY_BANKED in the exits
  file and completed whole, the
  differential and the Quickstart
  following in the same resumed chain.
  The negatives stand in full: the
  codespace gates never ran, the route
  standing refused on the account
  billing disallowance (HTTP 402) at
  this round's single banked probe, and
  that stands as the round's stated
  limitation, no figure in this round
  resting on a codespace run; the launch
  divergence stands measured and
  unrepaired by design of the charge,
  battery23 in its Round 22 form failing
  its fifteen text cells, battery11's W2
  failing on the help bytes, and the
  differential's help and parse errors
  section failing on the same texts,
  each named to UH-139, no figure in
  this round resting on a repaired or
  silent form of it; the formal hosted
  verdict stands on hosted green on the
  exact head plus the three reviews
  under the fleet's Actions-first rule,
  this lane not merging.

## Round 25. The PR 50 read-back in the remedy's form, the standing regression, the gate, the celled format boundaries, the inspect surface, the closure

- UH-156. Read-back of PR 50, discharged
  at this round's first hand through the
  API (fetch_readback25.py, banked at
  fetch_readback25.out): the chain of
  three commits, each CONTRACT.md alone
  on main 8650abf7 (slice
  a98a105462d0f0df1c4a5990a1bacc413b9db6b7
  at tree
  a83373d74493d3d725baeec803c5209e75f5f257,
  closure
  268e38ebbf5391ea852faf6b7b9f89bede4b9580
  at tree
  fd3d4d354368dff38fc9c44aaf63f2273a48de4b,
  completion
  2acfb8bdb00b67455220181293bf70407ff7f492
  at tree
  2bf4389b649e05fc13968ac0aaa3be4dc6ca683c);
  the landing squash
  1010fb3578dc5fc88c93cd7b25fde35e4777951c
  at tree
  2bf4389b649e05fc13968ac0aaa3be4dc6ca683c,
  merged 2026-12-19T16:59:09Z, its
  single parent 8650abf7. Every censused
  form stands banked whole at this hand
  under per-form readback filenames and
  byte-equal to Round 24's landed banks
  and to its red team's rt banks, each
  comparison standing true in the
  read-back bank: the Trunk note
  7869482251 at its 227-char merged form
  (created 2026-12-19T15:15:37Z, updated
  2026-12-19T16:59:10Z); the shell
  7869484460 at 10,618 chars in its
  final form (updated
  2026-12-19T16:51:23Z); merge comment
  7870917533 at 12 chars, posted
  2026-12-19T16:51:49Z; no review and no
  review comment stood at any poll of
  either head; the 523-char
  release-notes append on the closure
  body, cured by the re-patch whole to
  the lane's final body at 15,097 chars;
  hosted runs at twenty at each head and
  twenty-one at the post-landing hand,
  the Trunk Merge Queue (main) run named
  as the twenty-first; the owner
  completion record at body 29,753
  chars, the lane's final body standing
  as its prefix, with landing comment
  7871962437 at 4,406 chars, posted
  2026-12-19T18:00:04Z. The gate's
  resolution in one line: the codespace
  route stood refused at Round 24's
  single banked probe on the HTTP 402
  billing disallowance (cs_probe24.log,
  286 bytes, in the Round 24 scratch),
  so both of Round 24's gates ran by the
  local build-slot fallback, green
  whole, the gate scripts' flock lines
  standing in the corrected descriptor
  form and verified by hold test, the
  two builds' binaries byte-identical at
  sha256 23d668da. The three verdicts,
  one line each: spec APPROVE WITHHELD,
  one Minor (UH-155's final-head runs
  sentence standing wider than the runs,
  taken up in the first one-line
  statement below); standards APPROVE
  WITHHELD, two Minors (the gate
  report's bank name for the as-copied
  battery23 base bank, and the check-run
  censuses standing in no bank, taken up
  in the second and third one-line
  statements below); red team APPROVE,
  no findings. One-line statement:
  UH-155's final-head runs sentence in
  the body's UH-155 bullet states its
  twenty hosted runs as all completed
  success where the CodeRabbit run among
  them stands at neutral, the correcting
  clause (and the CodeRabbit check
  completed neutral) standing in the
  same sentence, and the closure head's
  matching sentence stands exact.
  One-line statement: Round 24's gate
  report names the as-copied battery23
  base bank as logs/battery23_orig.log,
  no bank stands under that name, and
  the bank stands as
  logs/battery23-ascopied.log at 6,509
  bytes with FAILURES: 30 (its head twin
  at logs/battery23-ascopied-head.log),
  no CONTRACT item or body text naming
  the log and no figure resting on the
  name. One-line statement: Round 24's
  check-run censuses stand in no bank,
  poll24.py having printed the check
  runs and the PR object to a stdout
  banked nowhere, the figures standing
  verified live at the standards hand
  (the closure head at twenty runs, all
  success or neutral, CodeQL among them;
  the final head at twenty-one with the
  queue run as the twenty-first), and
  this round's read-back banks both
  censuses whole
  (pr50_checkruns_finalhead.json at
  twenty-one runs, twenty completed
  success with the CodeRabbit run
  completed neutral and the queue run
  completed success as the twenty-first;
  pr50_checkruns_squash.json at thirteen
  runs, all completed success), this
  round's polls banking every census by
  this round's own charge. Item 3 of the
  storefront census stands PASSING in
  its settled form at this hand, the
  180-char sentence byte-identical in
  its three homes (the repository
  description, the Cargo.toml
  description field, and the README's
  lede at line 9), carried by this
  round, not repaired. UH-54 stands
  SETTLED by UH-138, carried by name as
  settled, not open, and not repaired by
  this round.

- UH-157. Standing regression, run whole
  at the base build in the CONTRACT's
  contracted forms, the pairing
  re-verified at this hand
  (verify_pairing25.py, banked at
  pairing25.log: the oracle copy at 22
  blobs against its API tree ffa48f27, 0
  mismatches; the base tree at 109 blobs
  against live main's tree 2bf4389b, 0
  mismatches; the base tree standing
  extracted blob by blob with every git
  id verified, extract25.out): battery10
  ALL PASS (235 rules, 24 tapes, 5,276
  events, 42,941 observations,
  8,181,065-byte document); battery11 at
  17 PASS with X989 and X990 failing as
  the settled pair and W2 failing on the
  launch help bytes; batteries 12 to 19
  whole, FAILURES: 0 each; battery20 at
  18 of 18 over 18 landed documents;
  battery21 at 31 of 31 over 40;
  battery22 in its extended form at 33
  of 33 with WX over 22 and battery23 in
  its extended form at 43 of 43 with AX
  over 22; battery24 in its extended
  form at 77 of 77 with CX; battery25 in
  its standing form at 11 of 11 with FX,
  its extended form standing pre-checked
  whole at 28 of 28 at UH-159; battery26
  standing pre-checked whole at 12 of 12
  at UH-160; battery23 in its Round 22
  form failing its fifteen text cells
  alone (FAILURES: 30, every failure a
  text-byte difference) while its
  landing cells, stdout cell, and
  cross-check pass; the oracle suite at
  28 passed; the differential at 15
  cases, 134 steps, 18 failures, every
  failure in its help and parse errors
  section as a launch-text difference,
  the harness unmodified at sha256
  110042d6 banked before and after the
  run; the Quickstart capture at the
  base tree at 1,687 bytes,
  byte-identical to Round 24's banked
  capture, its README half standing
  retired by the launch README; the head
  half of the regression stands charged
  to the completion. The base build the
  regression ran on stands as the gated
  base build's own bytes (1,986,912
  bytes, sha256 23d668da, verified at
  this hand and copied into this round's
  scratch from the Round 24 scratch's
  gated target-base, the two rounds'
  base trees differing in CONTRACT.md
  alone, which no build input carries),
  this round's own gate standing queued
  for the build slot at this item's
  drafting and its confirmation charged
  to UH-158's completion form. The
  launch divergence stands named to
  UH-139, which rewrote the port's
  argument texts for its additive
  surfaces: battery23 in its Round 22
  form failing its fifteen text cells on
  the launch argument texts alone,
  battery11's W2 failing on the help
  bytes, and the differential's help and
  parse errors section failing on the
  same texts, each standing measured at
  this round's base build exactly as at
  Round 24's, and repaired nowhere in
  this round; UH-138's
  scoring-preservation claim stands
  measured true on every scoring family,
  the differential's remaining fourteen
  sections standing ok whole.

- UH-158. The codespace gate route stood
  refused at its start probe:
  cs_probe25.sh ran once at
  2026-12-19T18:19:33Z and its create
  call returned HTTP 402, the billing
  disallowance standing since
  2026-12-01, its log (cs_probe25.log)
  standing at 286 bytes; the codespace
  gates never ran, and both gates ran by
  the local build-slot fallback in the
  standing form. The gate scripts' flock
  lines stood verified correct at this
  lane's hand before the first run
  (gate_base_local25.sh's guard at lines
  13 to 15 and gate_head_local25.sh's at
  lines 12 to 14 carrying the corrected
  descriptor form, descriptor 200 opened
  on the lock file with the
  UH25_LOCK_HELD guard, flock -x 200
  inside, and the PATH line naming the
  cargo bin directory). The base gate
  run's first launch
  (gate_base_run25.sh, at
  2026-12-19T18:20:00Z) stood queued for
  the build slot behind the fleet's
  gates, the slot's holder a test run of
  another lane standing at eleven
  seconds of processor time across its
  first sixty-six minutes, and a service
  restart at about 2026-12-19T20:18Z
  killed the launch while it queued, its
  start line banked alone at
  flock_hold_test25_launch1.log (43
  bytes). The run relaunched at
  2026-12-19T20:29:45Z acquired the slot
  at 2026-12-19T20:52:38Z, the hold
  test's first pass standing (a second
  attempt at the lock refused while the
  wrapper held it), and the base gate
  ran on the base-tree under the held
  slot from 2026-12-19T20:52:38Z to
  2026-12-19T20:56:19Z, green whole,
  cargo test 45 passed and 0 failed in
  the standing split (4 unit, 7
  ergonomics, 2 mcp, 26 scoring, 5
  shapes, and 1 doc test), the test,
  clippy, and fmt exits each 0, its
  binary 1,986,912 bytes at sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5,
  byte-identical to the copied Round 24
  gated build the regression's base half
  stands on, this gate standing as that
  evidence's confirmation; the hold
  test's second pass (an attempt
  acquiring the lock after the wrapper
  released it) stood at
  2026-12-19T21:59:28Z, after the slot's
  next holder released. The head gate
  ran standalone under
  gate_head_local25.sh's own flock
  lines, launched at 2026-12-19T20:59Z
  as the head chain's first step; the
  chain's first launch stood killed by
  this lane within its first minute on a
  stale filename in its split line
  (run_batteries24_head.sh standing
  where run_batteries25_head.sh was
  meant, the copied script's adaptation
  having missed the longer name), the
  gate script surviving the kill
  orphaned under its own flock lines and
  holding its queue place, and the
  chain's remaining steps ran by hand in
  the chain's order; the head gate ran
  on the closure tree from
  2026-12-19T21:59:28Z to
  2026-12-19T22:02:47Z, green whole,
  cargo test 45 passed and 0 failed in
  the standing split, the test, clippy,
  and fmt exits each 0, its binary
  1,986,912 bytes at the same sha256,
  byte-identical to the base build's.
  The banks stand at cs_probe25.log (286
  bytes), flock_hold_test25_launch1.log
  (43 bytes), flock_hold_test25.log (260
  bytes), logs/gate-base25-local.log
  (5,170 bytes), and
  logs/gate-head25-local.log (5,170
  bytes).

- UH-159. The Round 24 red team's
  seventeen uncelled shapes (its bank
  rt_attack25_out.txt) stood measured
  fresh at the base build by probe25b.py
  (exit 0, its log probe25b.log, the
  arms' bytes under formatforms25b/),
  every figure agreeing with the attack
  bank (X1's violating port rendering at
  521 bytes on its stdout with rc 3,
  X15's Quickstart tape at 1,687 bytes,
  X8's markdown rendering at 943 bytes,
  the X4 to X7 usage-error sizes at 230,
  229, 225, and 176 bytes, the oracle
  refusing every shape at rc 2). The
  seventeen stand celled as battery25's
  cells F12 to F28 (the landed shapes'
  bytes standing as their own pins, the
  usage-error shapes celled on the
  port's score usage-error constant), FX
  extended with the nine
  renderings-agree equalities the new
  cells imply, and the extension ran at
  the pre-check on the base build's
  bytes
  (logs/battery25-extended-precheck.log
  at 280 bytes) and gated at the head
  build (logs/battery25-head.log at 280
  bytes), the extended battery25
  standing at 28 of 28 with FX and
  FAILURES: 0 at each; its base split's
  standing form stands at 11 of 11 with
  FX (logs/battery25.log at 127 bytes).
  Every boundary class the surfaces
  state stands celled at its boundary:
  the byte-size classes by the
  landed-file cells, the refusal classes
  by the stderr cells, and the
  cross-surface equalities by FX.

- UH-160. The fresh surface is
  battery26, the port's inspect surface
  (the inspect subcommand standing
  additive since UH-139, outside the
  twin form by UH-144's scoping, the
  oracle carrying no inspect
  subcommand), proposed in progress.md
  before any probe ran. probe26.py (exit
  0, its log probe26.log, the arms'
  bytes under inspectforms26/) measured
  the surface at the base build: the
  json document at 1,794 bytes on the
  synthetic rules (6 rules standing, 5
  checkable, 1 unmeasured, 0
  duplicates), the table rendering at
  846 bytes, the landed json and text
  files byte-equal to their stdout
  forms, the bogus port's refusal at rc
  2 with 167 stderr bytes, the
  missing-rules refusal at rc 2 with 138
  stderr bytes, the missing-file refusal
  at rc 1 with 37 stderr bytes, the
  clean document at 572 bytes (1 rule),
  the empty document at 343 bytes (0
  rules), the duplicate document at 893
  bytes (2 rules standing, 1 duplicate
  counted and not listed, the unmeasured
  rule named), the equals-spelled table
  byte-equal to the space-spelled, the
  extra positional refused at rc 2 with
  118 stderr bytes, and the oracle
  refusing the subcommand whole at 114
  bytes on its invalid-choice error.
  Battery26 cells the surface as G1 to
  G12 with GX on the rendering
  equalities, and it ran at the
  pre-check on the base build
  (logs/battery26-precheck.log at 133
  bytes) and gated at the head build
  (logs/battery26-head.log at 133
  bytes), standing at 12 of 12 with GX
  and FAILURES: 0 at each.

- UH-161. Round 25 closes at 25 of 100
  on the chain of three commits (the
  slice
  1261f8d10782b9331a87872e960de661e59a7d4a
  at tree
  5d771e08faae6f1ba3e8e087be79605f2a018a02,
  the closure
  27cdb84cd8da6c44659e45db0d265d4e7a91af60
  at tree
  6b195a1a9f813900446e4f5d6ac8e1ad0c7b67fb,
  and this completion), each commit
  CONTRACT.md alone on main
  1010fb3578dc5fc88c93cd7b25fde35e4777951c,
  the pull request standing as PR 52.
  This item's step 0 account is scoped
  to the closure head; the final head's
  step 0 account stands in the body's
  UH-161 bullet and in the gate report,
  and the post-landing hands stand
  charged to the owner's read-back in
  Round 26. Step 0 at the closure head
  (27cdb84c) stood polled three times,
  every form banked whole at every poll
  under per-poll filenames and every
  census banked under its census25 name:
  the Trunk note (7873753554) at 403
  chars at every poll; the CodeRabbit
  shell (7873755081) at 5,584 chars
  still rendering at the first poll and
  settled at 12,201 chars at the second
  and third polls under Run ID
  5e21a2b7-91ff-4ee1-a417-c8837263030a
  on its labeled run-configuration line,
  its review-availability note recording
  the included allowance consumed with
  none remaining and its recent-review
  status recording no actionable
  comments generated; the body at 18,426
  chars as composed at the first poll,
  no summary append standing on it at
  that hand, and at 18,983 chars at the
  second and third polls with a 557-char
  CodeRabbit release-notes append
  standing on it past the composed text,
  the append standing charged to the
  re-patch whole at the final head; no
  review and no review comment stood at
  any poll; and the closure head's
  twenty hosted runs stood settling at
  the first poll (one gate run queued,
  CodeRabbit and four Analyze runs in
  progress, and CodeQL completed neutral
  at that hand) and stood all twenty
  completed success at the second and
  third polls, CodeQL and CodeRabbit
  among them. No CodeRabbit finding
  stood at the closure head, so no
  repair and no dismissal stands owed
  for that head. The placeholder scan
  (scan25.py, its dash and placeholder
  halves each proven on a planted
  control) stood clean over the item
  texts as staged at each head, over the
  body as composed, and over the gate
  report, its banks standing at
  scan25_slice.out, scan25_body.out,
  scan25_completion.out, and
  scan25_gate_final.out; the poll
  censuses (the printed census, the
  check runs, and the PR object) stand
  banked at every hand under per-poll
  filenames, and no run figure in any
  shipped text rests on an unbanked
  census. The environmental events stand
  each in its own clause: the codespace
  start probe stood refused at HTTP 402
  (UH-158); the first extraction attempt
  stood cut short by a service restart
  at 48 of 109 blobs, its output bank
  standing empty at 0 bytes
  (logs/extract25-try1-restart-partial.out),
  and the extraction stood re-run whole
  to 109 blobs with no mismatch; the
  base gate run's first launch stood
  killed by a service restart at about
  2026-12-19T20:18Z while it queued for
  the build slot, its start line banked
  alone (UH-158); the regression's base
  half ran on the copied Round 24 gated
  build's bytes, verified byte-identical
  at this lane's hand, and this round's
  base gate later built the identical
  bytes, standing as the confirmation
  (UH-157, UH-158); the oracle suite's
  first try failed on pytest standing
  off the default path (its bank
  logs/oracle-suite-try1-nopath.log at
  41 bytes) and the suite stood re-run
  whole with the user site-packages
  directory named on PYTHONPATH, 28
  passed (logs/oracle-suite.log at 99
  bytes); the head chain's first launch
  stood killed by this lane within its
  first minute on a stale filename in
  its split line, its head gate script
  surviving orphaned under its own flock
  lines, and the chain's remaining steps
  stood run by hand in the chain's order
  (UH-158); and the head split's first
  launch stood killed by a second
  service restart at about
  2026-12-19T22:15Z at its
  battery21-head unit, its relaunch
  skipping the nine units already banked
  and completing the rest on first tries
  (logs/exits-split25-head.txt). The
  head half of the regression stands
  complete: the head split mirrored the
  base split (the extended battery25 at
  28 of 28 with FX, battery26 at 12 of
  12 with GX, battery23 as copied at
  FAILURES: 30, battery11-head at 17
  PASS with W2, X989, and X990 failing,
  battery10-head at ALL PASS, batteries
  12 to 24 at FAILURES: 0), the head
  differential stood at 15 cases, 134
  steps, and 18 failures confined to its
  help and parse errors section with
  DIFF_EXIT 1 and the harness at its
  standing hash before and after, and
  the Quickstart captures at the two
  trees stood at 1,687 bytes each,
  byte-identical to each other and to
  Round 24's banked capture. The
  negatives stand in full: the codespace
  route stood refused and both gates ran
  by the local fallback; the launch
  divergence stood measured and
  unrepaired, carried by name to UH-139;
  and the merge act stands the queue's
  and the owner's, not this lane's, one
  /trunk merge comment standing charged
  to this lane's gate after the final
  head's polls.

## Round 26. The PR 52 read-back in the remedy's form, the standing regression, the gate, the celled inspect boundaries, the completions surface, the closure

- UH-162. Read-back of PR 52, discharged
  at this round's first hand through the
  API (fetch_readback26.py, banked at
  fetch_readback26.out): the chain of
  three commits, each CONTRACT.md alone
  on main 1010fb35 (slice
  1261f8d10782b9331a87872e960de661e59a7d4a
  at tree
  5d771e08faae6f1ba3e8e087be79605f2a018a02,
  closure
  27cdb84cd8da6c44659e45db0d265d4e7a91af60
  at tree
  6b195a1a9f813900446e4f5d6ac8e1ad0c7b67fb,
  completion
  041afe788cd97f09c89c10cd9d2900a2d427bd3f
  at tree
  9d4f769a60b0eb670ebf79a85fa5454a2246477f);
  the landing squash
  cf2d338d1ace600c95b0b03c53e965f5eb314b40
  at tree
  9d4f769a60b0eb670ebf79a85fa5454a2246477f,
  merged 2026-12-19T23:04:11Z, its
  single parent 1010fb35. Every censused
  form stands banked whole at this hand
  under per-form readback filenames and
  byte-equal to Round 25's landed banks
  and to its red team's rt banks, each
  comparison standing true in the
  read-back bank: the Trunk note
  7873753554 at its 227-char merged form
  (created 2026-12-19T19:58:37Z, updated
  2026-12-19T23:04:12Z); the shell
  7873755081 at 9,467 chars in its
  landed form (updated
  2026-12-19T22:54:41Z); merge comment
  7876213290 at 12 chars, posted
  2026-12-19T22:54:57Z; one review
  (6426854551, coderabbitai[bot],
  COMMENTED, 3,585 chars, commit
  041afe78) and one review comment
  (4990309293, 951 chars, on CONTRACT.md
  line 7516), each banked whole at this
  hand and byte-equal to its landed
  bank; the 483-char release-notes
  append on the final body, cured by the
  re-patch whole to the lane's final
  body at 26,223 chars; hosted runs at
  twenty at each head and twenty-one at
  the post-landing hand, the Trunk Merge
  Queue (main) run named as the
  twenty-first; the owner completion
  record at body 40,084 chars, the
  lane's final body standing as its
  prefix, with landing comment
  7877372079 at 5,164 chars, posted
  2026-12-20T00:20:22Z. The post-landing
  hands of Round 25, charged to this
  read-back by UH-161, stand discharged
  here: at the first landed poll the PR
  stood open with the note at its
  137-char queued form, the shell at
  9,467 chars, the merge comment
  standing, the body at 26,223 chars as
  patched, and twenty-one check runs
  with the queue run standing queued as
  the twenty-first over twenty completed
  success; at the second and third the
  PR stood closed merged at the squash
  above, the note at its merged form,
  and all twenty-one runs completed
  success, each form banked whole at
  every landed hand in Round 25's
  scratch and re-verified at this hand.
  The gate's resolution in one line: the
  codespace route stood refused at Round
  25's single banked probe on the HTTP
  402 billing disallowance
  (cs_probe25.log, 286 bytes, in the
  Round 25 scratch), so both of Round
  25's gates ran by the local build-slot
  fallback, green whole, the gate
  scripts' flock lines standing in the
  corrected descriptor form and verified
  by hold test before the first run, the
  two builds' binaries byte-identical at
  sha256 23d668da. The three verdicts,
  one line each: spec APPROVE, no
  findings; standards APPROVE, no
  findings; red team APPROVE, no
  findings. Item 3 of the storefront
  census stands PASSING in its settled
  form at this hand, the 180-char
  sentence byte-identical in its three
  homes (the repository description, the
  Cargo.toml description field, and the
  README's lede at line 9), carried by
  this round, not repaired. UH-54 stands
  SETTLED by UH-138, carried by name as
  settled, not open, and not repaired by
  this round.

- UH-163. Standing regression, run whole
  at the base build in the CONTRACT's
  contracted forms, the pairing
  re-verified at this hand
  (verify_pairing26.py, banked at
  pairing26.log: the oracle copy at 22
  blobs against its API tree ffa48f27, 0
  mismatches; the base tree at 109 blobs
  against live main's tree 9d4f769a, 0
  mismatches; the base tree standing
  extracted blob by blob with every git
  id verified, extract26.out): battery10
  ALL PASS (235 rules, 24 tapes, 5,276
  events, 42,941 observations,
  8,181,065-byte document); battery11 at
  17 PASS with X989 and X990 failing as
  the settled pair and W2 failing on the
  launch help bytes; batteries 12 to 19
  whole, FAILURES: 0 each; battery20 at
  18 of 18 over 18 landed documents;
  battery21 at 31 of 31 over 40;
  battery22 in its extended form at 33
  of 33 with WX over 22 and battery23 in
  its extended form at 43 of 43 with AX
  over 22; battery24 in its extended
  form at 77 of 77 with CX; battery25 in
  its extended form at 28 of 28 with FX;
  battery26 in its extended form at 32
  of 32 with GX, its extension standing
  pre-checked whole at UH-165; battery27
  standing pre-checked whole at 11 of 11
  at UH-166 and run whole here at 11 of
  11 with HX; battery23 in its Round 22
  form failing its fifteen text cells
  alone (FAILURES: 30, every failure a
  text-byte difference) while its
  landing cells, stdout cell, and
  cross-check pass; the oracle suite at
  28 passed; the differential at 15
  cases, 134 steps, 18 failures, every
  failure in its help and parse errors
  section as a launch-text difference,
  the harness unmodified at sha256
  110042d6 banked before and after the
  run; the Quickstart capture at the
  base tree at 1,687 bytes,
  byte-identical to Round 25's banked
  capture, its README half standing
  retired by the launch README; the head
  half of the regression stands charged
  to the completion. The base build the
  regression ran on stands as the gated
  base build's own bytes (1,986,912
  bytes, sha256 23d668da, verified at
  this hand and copied into this round's
  scratch from the Round 25 scratch's
  gated target-base, the two rounds'
  base trees differing in CONTRACT.md
  alone, which no build input carries),
  this round's own gate standing as its
  confirmation in UH-164's completion
  form. The launch divergence stands
  named to UH-139, which rewrote the
  port's argument texts for its additive
  surfaces: battery23 in its Round 22
  form failing its fifteen text cells on
  the launch argument texts alone,
  battery11's W2 failing on the help
  bytes, and the differential's help and
  parse errors section failing on the
  same texts, each standing measured at
  this round's base build exactly as at
  Round 25's, and repaired nowhere in
  this round; UH-138's
  scoring-preservation claim stands
  measured true on every scoring family,
  the differential's remaining fourteen
  sections standing ok whole.

- UH-164. The codespace gate route stood
  refused at its start probe:
  cs_probe26.sh ran once at
  2026-12-20T00:36:27Z and its ssh call
  stood refused with HTTP 402, the
  billing disallowance standing since
  2026-12-01, its log (cs_probe26.log)
  standing at 286 bytes; the codespace
  gates never ran, and both gates ran by
  the local build-slot fallback in the
  standing form. The gate scripts' flock
  lines stood verified correct at this
  lane's hand before the first run
  (gate_base_local26.sh's guard at lines
  13 to 15 and gate_head_local26.sh's at
  lines 12 to 14 carrying the corrected
  descriptor form, descriptor 200 opened
  on the lock file with the
  UH26_LOCK_HELD guard, flock -x 200
  inside, and the PATH line naming the
  cargo bin directory), the hold test
  standing in the base gate run's own
  wrapper (gate_base_run26.sh) in its
  single-acquisition form. The base gate
  run launched at 2026-12-20T00:38:28Z
  stood queued for the build slot behind
  the fleet's gates for fifty-five
  minutes, the slot's standing holder a
  test run of another lane standing at
  eleven seconds of processor time
  across its first sixty-six minutes,
  measured at this lane's hand and
  banked at slot_holder26.txt, and this
  lane kept the run queued in its place
  rather than bypass the slot, staging
  the slice on this item's charged
  completion form while the run queued;
  the wrapper acquired the slot at
  2026-12-20T01:33:40Z, the hold test's
  first pass standing (a second attempt
  at the lock refused while the wrapper
  held it), and the base gate ran on the
  base-tree under the held slot from
  2026-12-20T01:33:40Z to
  2026-12-20T01:36:55Z, green whole,
  cargo test 45 passed and 0 failed in
  the standing split (4 unit, 7
  ergonomics, 2 mcp, 26 scoring, 5
  shapes, and 1 doc test), the test,
  clippy, and fmt exits each 0, its
  binary 1,986,912 bytes at sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5,
  byte-identical to the copied Round 25
  gated build the regression's base half
  stands on, this gate standing as that
  evidence's confirmation; the hold
  test's second pass (an attempt
  acquiring the lock after the wrapper
  released it) stood in the same run,
  the two passes banked at
  flock_hold_test26.log (256 bytes). The
  head gate ran standalone under
  gate_head_local26.sh's own flock lines
  as the head chain's first step
  (head_chain26.sh, launched
  2026-12-20T01:47:41Z), queued for the
  build slot in its turn, and ran on the
  closure tree from 2026-12-20T02:00:38Z
  to 2026-12-20T02:02:11Z, green whole,
  cargo test 45 passed and 0 failed in
  the standing split, the test, clippy,
  and fmt exits each 0, its binary
  1,986,912 bytes at the same sha256,
  byte-identical to the base build's.
  The banks stand at cs_probe26.log (286
  bytes), cs_probe26_instant.txt (21
  bytes), flock_hold_test26.log (256
  bytes), logs/gate-base26-local.log
  (4,958 bytes), and
  logs/gate-head26-local.log (4,958
  bytes).

- UH-165. The Round 25 red team's twenty
  uncelled shapes (its bank
  rt_attack26_out.txt) stood measured
  fresh at the base build by probe26b.py
  (exit 0, its log probe26b.log, the
  arms' bytes under inspectforms26b/),
  every figure agreeing with the attack
  bank (A5's, A6's, and A10's table
  renderings at 846 bytes standing
  byte-equal to G2's bank, A11's and
  A14's documents at 1,794 bytes
  byte-equal to G1's, A9's landed
  document at 1,794 bytes and A20's
  landed document at its last path at
  1,794 bytes, each byte-equal to G1's
  document, A17's document at 572 bytes
  byte-equal to G8's clean document,
  A12's help text at 332 bytes, A15's
  triple-duplicate document at 616
  bytes, A18's table rendering of the
  unmeasured rule alone at 436 bytes,
  the refusals standing at A1 166, A2
  167, A3 162, A4 135, A7 59, A8 45, A13
  36, A16 42, and A19 170 stderr bytes,
  the oracle refusing every shape at rc
  2 with 114 bytes). The twenty stand
  celled as battery26's cells G13 to G32
  (the landed shapes' bytes standing as
  their own pins, the usage-error shapes
  celled on the port's inspect
  usage-error constants), GX extended
  with the eight renderings-agree
  equalities the new cells imply, and
  the extension ran at the pre-check on
  the base build's bytes
  (logs/battery26-extended-precheck.log
  at 313 bytes), whole in the base split
  (logs/battery26.log at 313 bytes), and
  gated at the head build
  (logs/battery26-head.log at 313
  bytes), the extended battery26
  standing at 32 of 32 with GX and
  FAILURES: 0 at each; its standing
  form's subset stands clean in its own
  pre-check bank
  (logs/battery26-standing-precheck.log).
  Every boundary class the surfaces
  state stands celled at its boundary:
  the byte-size classes by the
  landed-file cells, the refusal classes
  by the stderr cells, and the
  cross-surface equalities by GX.

- UH-166. The fresh surface is
  battery27, the port's completions
  surface (the completions subcommand
  standing additive since UH-139,
  outside the twin form by UH-144's
  scoping, the oracle carrying no
  completions subcommand), proposed in
  progress.md before any probe ran.
  probe27.py (exit 0, its log
  probe27.log, the arms' bytes under
  completionsforms27/) measured the
  surface at the base build: the bash
  script at 2,115 bytes, the zsh script
  at 2,272 bytes, the fish script at
  1,945 bytes, the powershell script at
  1,024 bytes, the four pairwise
  distinct and each carrying the five
  subcommand names; the bogus shell
  refused at rc 2 with 177 stderr bytes,
  the missing shell at rc 2 with 131,
  the extra positional at rc 2 with 118
  at the top level, the cased spelling
  BASH at rc 2 with 176; the help text
  at 177 bytes; the -- separator
  accepted with its bytes byte-equal to
  the bash script's; the zsh script in
  the fixture directory byte-equal to
  its plain form with no input read and
  no file landed; and the oracle
  refusing the subcommand whole at 118
  bytes on its invalid-choice error.
  Battery27 cells the surface as H1 to
  H11 with HX on the distinctness,
  name-carriage, and separator
  equalities, and it ran at the
  pre-check on the base build
  (logs/battery27-precheck.log at 128
  bytes), whole in the base split
  (logs/battery27.log at 128 bytes), and
  gated at the head build
  (logs/battery27-head.log at 128
  bytes), standing at 11 of 11 with HX
  and FAILURES: 0 at each.

- UH-167. Round 26 closes at 26 of 100
  on the chain of three commits (the
  slice
  56f1a6fa43166897bf35c8e7203cf6e23c9c2507
  at tree
  d7037041d207ec6afbbc9a31cc4c24e556479e4a,
  the closure
  ee87cc8dc643e2d89ea2a5a5f8c0553f0f120f68
  at tree
  a1fe141fb1e71e1c984ed3d479f5a521b86d1258,
  and this completion), each commit
  CONTRACT.md alone on main
  cf2d338d1ace600c95b0b03c53e965f5eb314b40,
  the pull request standing as PR 54.
  This item's step 0 account is scoped
  to the closure head; the final head's
  step 0 account stands in the body's
  UH-167 bullet and in the gate report,
  and the post-landing hands stand
  charged to the owner's read-back in
  Round 27. Step 0 at the closure head
  (ee87cc8d) stood polled three times,
  every form banked whole at every poll
  under per-poll filenames and every
  census banked under its census26 name:
  the Trunk note (7878398581) at 403
  chars at every poll; the CodeRabbit
  shell (7878399942) at 5,584 chars
  still rendering at the first and
  second polls and settled at 13,710
  chars at the third poll (updated
  2026-12-20T01:42:59Z) under Run ID
  4696082c-3fdd-4642-8339-afd263c10c54
  on its labeled run-configuration line,
  its recent-review status recording no
  actionable comments generated and its
  Merge Risk standing Minimal; the body
  at 18,060 chars as composed at the
  first poll, no append standing on it
  at that hand, and at 18,422 chars at
  the second and third polls with a
  362-char CodeRabbit release-notes
  append standing on it past the
  composed text, the append standing
  charged to the re-patch whole at the
  final head; no review and no review
  comment stood at any poll; and the
  closure head's hosted runs stood
  settling at the first poll (eighteen
  runs listed, CodeRabbit, the Analyze
  (actions) run, and one macos-latest
  run in progress, eight runs queued,
  and seven runs completed success, the
  gate run among them) and stood at
  twenty, all completed success, at the
  second and third polls, CodeQL among
  them. No CodeRabbit finding stood at
  the closure head, so no repair and no
  dismissal stands owed for that head.
  The placeholder scan (scan26.py, its
  dash and placeholder halves each
  proven on a planted control) stood
  clean over the item texts as staged at
  each head, over the body as composed,
  and over the gate report, its banks
  standing at scan26_slice.out,
  scan26_body.out,
  scan26_completion.out, and
  scan26_gate_final.out; the poll
  censuses (the printed census, the
  check runs, and the PR object) stand
  banked at every hand under per-poll
  filenames, and no run figure in any
  shipped text rests on an unbanked
  census. The environmental events stand
  each in its own clause: the codespace
  start probe stood refused at HTTP 402
  (UH-164); the base gate run stood
  queued for the build slot behind the
  fleet's gates from its launch at
  2026-12-20T00:38:28Z to its
  acquisition at 2026-12-20T01:33:40Z,
  the slot's standing holder a test run
  of another lane standing at eleven
  seconds of processor time across its
  first sixty-six minutes, and this lane
  kept the run queued in its place
  rather than bypass the slot, staging
  the slice on UH-164's charged
  completion form while the run queued,
  the gate landing before the closure
  head's polls completed (UH-164); the
  regression's base half ran on the
  copied Round 25 gated build's bytes,
  verified byte-identical at this lane's
  hand, and this round's base gate later
  built the identical bytes, standing as
  the confirmation (UH-163, UH-164); and
  a service restart interrupted this
  lane's monitoring call in the minutes
  after the head chain's completion at
  2026-12-20T02:24:20Z, no run of this
  round standing in flight at it and
  every bank standing verified on disk
  after it. The head half of the
  regression stands complete: the head
  split mirrored the base split
  (battery26 in its extended form at 32
  of 32 with GX, battery27 at 11 of 11
  with HX, battery25 in its extended
  form at 28 of 28 with FX, battery23 as
  copied at FAILURES: 30, battery11-head
  at 17 PASS with W2, X989, and X990
  failing, battery10-head at ALL PASS,
  batteries 12 to 24 at FAILURES: 0),
  the head differential stood at 15
  cases, 134 steps, and 18 failures
  confined to its help and parse errors
  section with DIFF_EXIT 1 and the
  harness at its standing hash before
  and after, and the Quickstart captures
  at the two trees stood at 1,687 bytes
  each, byte-identical to each other and
  to Round 25's banked capture. The
  negatives stand in full: the codespace
  route stood refused and both gates ran
  by the local fallback; the launch
  divergence stood measured and
  unrepaired, carried by name to UH-139;
  and the merge act stands the queue's
  and the owner's, not this lane's, one
  /trunk merge comment standing charged
  to this lane's gate after the final
  head's polls.

## Round 27. The PR 54 read-back in the remedy's form, the standing regression, the gate, the celled completions boundaries, the mcp-config surface, the closure

- UH-168. Read-back of PR 54, discharged
  at this round's first hand through the
  API (fetch_readback27.py, banked at
  fetch_readback27.out): the chain of
  three commits, each CONTRACT.md alone
  on main cf2d338d (slice
  56f1a6fa43166897bf35c8e7203cf6e23c9c2507
  at tree
  d7037041d207ec6afbbc9a31cc4c24e556479e4a,
  closure
  ee87cc8dc643e2d89ea2a5a5f8c0553f0f120f68
  at tree
  a1fe141fb1e71e1c984ed3d479f5a521b86d1258,
  completion
  8f743648304a7391927008b989637ca1ea20aec8
  at tree
  0654921235df1b13c28715fe7b9317736b2fc792);
  the landing squash
  3dfc6131a8771c74cdafcfedad110032e4229aef
  at tree
  0654921235df1b13c28715fe7b9317736b2fc792,
  merged 2026-12-20T02:49:11Z, its
  single parent cf2d338d. Every censused
  form stands banked whole at this hand
  under per-form readback filenames and
  byte-equal to Round 26's landed banks
  and to its red team's rt banks, each
  comparison standing true in the
  read-back bank: the Trunk note
  7878398581 at its 227-char merged form
  (created 2026-12-20T01:39:20Z, updated
  2026-12-20T02:49:12Z); the shell
  7878399942 at 12,215 chars in its
  landed form (updated
  2026-12-20T02:40:04Z); merge comment
  7879161516 at 12 chars, posted
  2026-12-20T02:40:43Z; no review and no
  review comment stood at any hand; the
  owner completion record at body 30,948
  chars, the lane's final body at 20,702
  chars standing as its prefix with the
  record at 10,246 chars appended past
  it, with landing comment 7879734224 at
  3,463 chars, posted
  2026-12-20T03:27:57Z, byte-equal to
  the owner's comment text as
  substituted. The check-run censuses
  stand BANKED at this hand
  (pr54_checkruns_finalhead.json and
  pr54_checkruns_squash.json): at the
  final head 8f743648, twenty-one runs
  stand, twenty completed success with
  the CodeRabbit run completed neutral,
  the Trunk Merge Queue (main) run named
  as the twenty-first; at the squash
  3dfc6131, seventeen runs stand, all
  completed success. The post-landing
  hands of Round 26, charged to this
  read-back by UH-167, stand discharged
  here: at the first landed poll the PR
  stood open with the note at its
  137-char queued form, the merge
  comment standing, the body at 20,702
  chars as patched, and twenty-one check
  runs with the queue run standing
  queued as the twenty-first over
  nineteen completed success and the
  CodeRabbit run completed neutral; at
  the second the same forms stood; at
  the third the note stood at 206 chars
  with the queue run in progress; at the
  fourth and fifth the PR stood closed
  merged at the squash above, the note
  at its 227-char merged form, and all
  twenty-one runs stood completed at
  their final conclusions, the queue run
  completed success as the twenty-first,
  each form banked whole at every landed
  hand in Round 26's scratch and
  re-verified at this hand. The gate's
  resolution in one line: the codespace
  route stood refused at Round 26's
  single banked probe on the HTTP 402
  billing disallowance (cs_probe26.log,
  286 bytes, in the Round 26 scratch),
  so both of Round 26's gates ran by the
  local build-slot fallback, green
  whole, the gate scripts' flock lines
  standing in the corrected descriptor
  form and verified by hold test before
  the first run, the two builds'
  binaries byte-identical at sha256
  23d668da. The three verdicts, one line
  each: spec APPROVE WITHHELD, one
  Minor; standards APPROVE WITHHELD, one
  Minor; red team APPROVE, no findings.
  The one-line statement owed from Round
  26 stands discharged here: the lane's
  composition fault (the final body's
  UH-167 bullet as first patched
  claiming the final head's twenty
  hosted runs all completed success
  against the banked nineteen with the
  CodeRabbit run completed neutral) and
  its in-round cure (the re-patch whole
  to the body at 20,702 chars, the
  corrected read banked at the final4
  poll) stand in Round 26's gate report
  alone, in no clause of UH-167 and
  nowhere in the body. Item 3 of the
  storefront census stands PASSING in
  its settled form at this hand, the
  180-char sentence byte-identical in
  its three homes (the repository
  description, the Cargo.toml
  description field, and the README's
  lede at line 9), carried by this
  round, not repaired. UH-54 stands
  SETTLED by UH-138, carried by name as
  settled, not open, and not repaired by
  this round.

- UH-169. Standing regression, run whole
  at the base build in the CONTRACT's
  contracted forms, the pairing
  re-verified at this hand
  (verify_pairing27.py, banked at
  pairing27.log: the oracle copy at 22
  blobs against its API tree ffa48f27, 0
  mismatches; the base tree at 109 blobs
  against live main's tree 06549212, 0
  mismatches; the base tree standing
  extracted blob by blob with every git
  id verified, extract27.out): battery10
  ALL PASS (235 rules, 24 tapes, 5,276
  events, 42,941 observations,
  8,181,065-byte document); battery11 at
  17 PASS with X989 and X990 failing as
  the settled pair and W2 failing on the
  launch help bytes, its unit standing
  at its third try in the split's
  accounting (logs/exits-split27.txt),
  its first two tries failing on this
  lane's own setup fault, the copied
  file set omitting battery10_copy.py,
  which battery11 imports, the copy
  landed from the Round 26 scratch
  before the third try ran whole at the
  standing figures; batteries 12 to 19
  whole, FAILURES: 0 each; battery20 at
  18 of 18 over 18 landed documents;
  battery21 at 31 of 31 over 40;
  battery22 in its extended form at 33
  of 33 with WX over 22 and battery23 in
  its extended form at 43 of 43 with AX
  over 22; battery24 in its extended
  form at 77 of 77 with CX; battery25 in
  its extended form at 28 of 28 with FX;
  battery26 in its extended form at 32
  of 32 with GX; battery27 in its
  extended form at 29 of 29 with HX, its
  extension standing pre-checked whole
  at UH-171; battery28 standing
  pre-checked whole at 10 of 10 at
  UH-172 and run whole here at 10 of 10
  with JX; battery23 in its Round 22
  form failing its fifteen text cells
  alone (FAILURES: 30, every failure a
  text-byte difference) while its
  landing cells, stdout cell, and
  cross-check pass; the oracle suite at
  28 passed; the differential at 15
  cases, 134 steps, 18 failures, every
  failure in its help and parse errors
  section as a launch-text difference,
  the harness unmodified at sha256
  110042d6 banked before and after the
  run, its body byte-identical to Round
  26's banked differential past the
  header hash lines; the Quickstart
  capture at the base tree at 1,687
  bytes, byte-identical to Round 26's
  banked capture, its README half
  standing retired by the launch README;
  the head half of the regression stands
  charged to the completion. The base
  build the regression ran on stands as
  the gated base build's own bytes
  (1,986,912 bytes, sha256 23d668da,
  verified at this hand and copied into
  this round's scratch from the Round 26
  scratch's gated target-base, the two
  rounds' base trees differing in
  CONTRACT.md alone, which no build
  input carries), this round's own gate
  standing as its confirmation in
  UH-170. The launch divergence stands
  named to UH-139, which rewrote the
  port's argument texts for its additive
  surfaces: battery23 in its Round 22
  form failing its fifteen text cells on
  the launch argument texts alone,
  battery11's W2 failing on the help
  bytes, and the differential's help and
  parse errors section failing on the
  same texts, each standing measured at
  this round's base build exactly as at
  Round 26's, and repaired nowhere in
  this round; UH-138's
  scoring-preservation claim stands
  measured true on every scoring family,
  the differential's remaining fourteen
  sections standing ok whole.

- UH-170. The codespace gate route stood
  refused at its start probe:
  cs_probe27.sh ran once at
  2026-12-20T03:41:08Z and its ssh call
  stood refused with HTTP 402, the
  billing disallowance standing since
  2026-12-01, its log (cs_probe27.log)
  standing at 286 bytes; the codespace
  gates never ran, and both gates stand
  charged to the local build-slot
  fallback in the standing form. The
  gate scripts' flock lines stood
  verified correct at this lane's hand
  before the first run
  (gate_base_local27.sh's guard at lines
  13 to 15 and gate_head_local27.sh's at
  lines 12 to 14 carrying the corrected
  descriptor form, descriptor 200 opened
  on the lock file with the
  UH27_LOCK_HELD guard, flock -x 200
  inside, and the PATH line naming the
  cargo bin directory), the hold test
  standing in the base gate run's own
  wrapper (gate_base_run27.sh) in its
  single-acquisition form. The base gate
  run launched at 2026-12-20T03:45:19Z
  stood queued for the build slot behind
  the fleet's gates for twenty-nine
  minutes, and this lane kept the run
  queued in its place rather than bypass
  the slot; the wrapper acquired the
  slot at 2026-12-20T04:14:30Z, the hold
  test's first pass standing (a second
  attempt at the lock refused while the
  wrapper held it), and the base gate
  ran on the base-tree under the held
  slot from 2026-12-20T04:14:31Z to
  2026-12-20T04:18:17Z, green whole,
  cargo test 45 passed and 0 failed in
  the standing split (4 unit, 7
  ergonomics, 2 mcp, 26 scoring, 5
  shapes, and 1 doc test), the test,
  clippy, and fmt exits each 0, its
  binary 1,986,912 bytes at sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5,
  byte-identical to the copied Round 26
  gated build the regression's base half
  stands on, this gate standing as that
  evidence's confirmation; the hold
  test's second pass (an attempt
  acquiring the lock after the wrapper
  released it) stood in the same run,
  the two passes banked at
  flock_hold_test27.log (256 bytes). The
  head gate ran standalone under
  gate_head_local27.sh on the closure
  tree (gate start 2026-12-20T04:45:02Z,
  gate end 2026-12-20T04:48:01Z), green
  whole (cargo test 45 passed and 0
  failed in the standing split, the
  test, clippy, and fmt exits each 0),
  its binary 1,986,912 bytes at sha256
  23d668da byte-identical to the base
  gate's, the two gates' binaries
  standing byte-identical at both
  builds. The banks stand at
  cs_probe27.log (286 bytes),
  cs_probe27_instant.txt (21 bytes),
  flock_hold_test27.log (256 bytes),
  logs/gate-base27-local.log (5,170
  bytes), and logs/gate-head27-local.log
  (5,170 bytes), every gate bank
  standing named here with its size.

- UH-171. The Round 26 red team's
  eighteen uncelled shapes (its bank
  rt_attack27_out.txt) stood measured
  fresh at the base build by probe27b.py
  (exit 0, its log probe27b.log, the
  arms' bytes under
  completionsforms27b/), every figure
  agreeing with the attack bank (all
  thirty-six arm figures matching the
  bank's own record, and every one of
  the seventy-two probe bank files
  standing byte-equal to the red team's
  own attack banks): the refusals
  standing at X1 175, X2 176, X3 182, X4
  176, X5 172, X6 177, X7 174, X8 126,
  and X9 117 stderr bytes, X6's
  near-miss bash2 standing in H5's form
  differing only at the name; the
  trailing separator at X10 accepted,
  its script at 2,115 bytes byte-equal
  to H1's bank; the separator alone at
  X11 refused at 131, byte-equal to H6's
  refusal bytes; the cased spelling
  after the separator at X12 refused at
  176, byte-equal to H9's; an extra
  after the separator at X13 refused at
  118, byte-equal to H7's; the short
  help flag at X14 rendering 177,
  byte-equal to H8's help text; the
  version flag inside the subcommand at
  X15 refused at 131, byte-equal to
  H6's; help after a valid shell at X16
  rendering 177, byte-equal to H8's; an
  extra after powershell at X17 refused
  at 118, byte-equal to H7's; help
  before a valid shell at X18 rendering
  177, byte-equal to H8's; and the
  oracle refusing the subcommand whole
  at rc 2 with 118 bytes at every shape.
  The eighteen stand celled as
  battery27's cells H12 to H29 (the
  refusal shapes' stderr bytes standing
  as their own pins, the accepted and
  help shapes celled on the standing
  constants their bytes stand byte-equal
  to), HX extended with the four
  recorded-stdout equalities the new
  cells imply (H21 to H1, and H25, H27,
  and H29 to H8), the refusal cells'
  equalities to H6, H7, and H9 standing
  enforced by their pins themselves, and
  the extension ran at the pre-check on
  the base build's bytes
  (logs/battery27-extended-precheck.log
  at 290 bytes) and whole in the base
  split (logs/battery27.log at 290
  bytes), the extended battery27
  standing at 29 of 29 with HX and
  FAILURES: 0 at each; its standing
  form's subset stands clean in its own
  pre-check bank
  (logs/battery27-standing-precheck.log
  at 128 bytes); the gated run at the
  head build stands in the head split
  (logs/battery27-head.log at 290 bytes,
  29 of 29 with HX and FAILURES: 0, its
  unit standing SUCCESS on its first try
  in the head split's accounting,
  logs/exits-split27-head.txt at 2,257
  bytes). One correction stands in this
  item as amended: the equality list in
  the sentence above stood at H5, H6,
  H7, and H9 in this item's slice and
  closure forms, and H5 stands removed
  from it on the closure head's
  CodeRabbit finding (review 6428345042,
  review comment 4991381625), the
  finding standing VALID on its premise
  verified at this lane's hand: the
  cased and near-miss refusal cells pin
  their own spellings' bytes, which
  differ from H5's bytes at the name,
  X6's standing equal in length alone at
  177 bytes, so no byte equality to H5
  stands enforced by any pin; the
  likeness to H5 stands as the form
  comparison stated in this item (X6
  standing in H5's form differing only
  at the name), not a byte equality, and
  the remaining equalities stand as
  verified. Every boundary class the
  surfaces state stands celled at its
  boundary: the spelling classes by the
  stderr cells, the separator classes by
  their own cells, and the cross-surface
  equalities by HX.

- UH-172. The fresh surface is
  battery28, the port's mcp-config
  surface (the mcp-config subcommand
  standing additive since UH-140,
  outside the twin form by UH-144's
  scoping, the oracle carrying no
  mcp-config subcommand), proposed in
  progress.md before any probe ran. Its
  freshness census stands verified
  against the CONTRACT's standing items
  at this hand: UH-140 added the
  subcommand for the three clients, its
  evidence standing in the crate's own
  test suite and in no battery; UH-136's
  argument surface (battery23) pins the
  top-level usage and help lines naming
  mcp-config among the five subcommands
  and the top-level invalid-choice line
  naming it, name carriage only, and
  never invokes the subcommand; UH-166's
  cross-check holds the four completion
  scripts each carrying the mcp-config
  name, name carriage only; and no
  standing item invokes mcp-config or
  cells what it renders or refuses.
  probe28.py (exit 0, its log
  probe28.log, the arms' bytes under
  mcconfigforms28/) measured the surface
  at the base build: the claude-code
  snippet at 99 bytes and the cursor
  snippet at 99 bytes, byte-identical to
  each other in the JSON mcpServers
  form; the codex snippet at 57 bytes in
  the TOML form, distinct from both; the
  bogus client refused at rc 2 with 173
  stderr bytes, the missing client at rc
  2 with 130, the extra positional at rc
  2 with 118 at the top level, the cased
  spelling CLAUDE-CODE at rc 2 with 179;
  the help text at 176 bytes; the --
  separator accepted with its bytes
  byte-equal to the claude-code
  snippet's; the claude-code snippet in
  the fixture directory byte-equal to
  its plain form with no input read and
  no file landed; and the oracle
  refusing the subcommand whole at 117
  bytes on its invalid-choice error at
  every cell. Battery28 cells the
  surface as J1 to J10 with JX on the
  measured equalities (J1 and J3
  byte-equal, J2 distinct from both,
  each snippet carrying the unheard
  server name and the mcp marker, J9 and
  J10 byte-equal to J1), and it ran at
  the pre-check on the base build
  (logs/battery28-precheck.log at 116
  bytes) and whole in the base split
  (logs/battery28.log at 116 bytes),
  standing at 10 of 10 with JX and
  FAILURES: 0 at each; the gated run at
  the head build stands in the head
  split (logs/battery28-head.log at 116
  bytes, 10 of 10 with JX and FAILURES:
  0, its unit standing SUCCESS on its
  first try in the head split's
  accounting,
  logs/exits-split27-head.txt at 2,257
  bytes). One drafting change from the
  proposal stands on the probe's
  evidence: the proposal's JX held the
  three snippets pairwise distinct, and
  the probe measures the claude-code and
  cursor snippets byte-identical, so JX
  stands contracted in the measured form
  stated here.

- UH-173. Round 27 closes at 27 of 100
  on the chain of four commits (the
  slice
  1e96d5b4e9ca2a7406705cbb8d2e3e4d02f9b514
  at tree
  dbc3b9b4c83ef15686b4c4864104db51c9fa9741,
  the closure
  5df2a417533302313345d794870dbf4bcb5b5c74
  at tree
  8025c464e3667d2a78128b7cae397bc290491271,
  the amendment
  7eba670cd44fa28cc10d22b5ef72b20feda25be5
  at tree
  7594fe5d1de125fc79f7b1facbb242e9e01625f4,
  and this completion), each commit
  CONTRACT.md alone on main
  3dfc6131a8771c74cdafcfedad110032e4229aef,
  the pull request standing as PR 56.
  This item's step 0 account is scoped
  to the closure and amendment heads;
  the final head's step 0 account stands
  in the body's UH-173 bullet and in the
  gate report, and the post-landing
  hands stand charged to the owner's
  read-back in Round 28. Step 0 at the
  closure head (5df2a417) stood polled
  three times, every form banked whole
  at every poll under per-poll filenames
  and every census banked under its
  census27 name: the Trunk note
  (7880492889) at 403 chars at every
  poll; the CodeRabbit shell
  (7880493990) at 5,584 chars still
  rendering at the first and second
  polls and settled at 11,132 chars at
  the third poll (updated
  2026-12-20T04:34:01Z) under Run ID
  074ee662-9deb-42e1-8996-604ef88f9f24
  on its run links, its Merge Risk
  standing Low; the body at 20,240 chars
  as composed at the first poll, no
  append standing on it at that hand,
  and at 20,745 chars at the second and
  third polls with a 505-char CodeRabbit
  release-notes append standing on it
  past the composed text, the append
  standing cured by the re-patch whole
  at the final head; a CodeRabbit review
  stood at the third poll (6428345042,
  COMMENTED, 4,848 chars, on the closure
  commit) with one review comment
  (4991381625, 1,910 chars, on
  CONTRACT.md line 8616) carrying one
  Minor finding; and the closure head's
  hosted runs stood settling at the
  first poll (eighteen runs listed, runs
  in progress and queued among them, the
  gate run completed success among the
  completed) and stood at twenty at the
  second poll, nineteen completed
  success with the CodeRabbit run in
  progress, and at twenty, all completed
  success, at the third poll, the
  CodeRabbit run completed success among
  them. The finding stood VALID and
  stands repaired in the amendment: it
  charged that UH-171's equality list
  claimed byte equalities to H5, H6, H7,
  and H9 standing enforced by the
  refusal cells' pins, where X6's
  refusal bytes differ from H5's at the
  name, equal length at 177 bytes not
  establishing equal content; its
  premise stood verified at this lane's
  hand against the probe banks and the
  battery's own constants before the
  repair stood, and the amendment
  (7eba670c, CONTRACT.md alone)
  corrected UH-171's list to H6, H7, and
  H9 with a correction sentence standing
  in the item, the likeness to H5
  standing as the form comparison the
  item states; the embedded agent-prompt
  boilerplate in the review and the
  review comment stood dispositioned on
  its merits against the CONTRACT text
  and never followed. Step 0 at the
  amendment head (7eba670c) stood polled
  three times in the same banking form:
  the note at 403 chars at every poll;
  the shell re-rendered at 13,515 chars
  (updated 2026-12-20T04:57:29Z) under
  Run ID
  858325ef-4704-4398-ae5d-35aa6163ed63
  on its labeled run-configuration line,
  its Merge Risk standing Low; the body
  at 20,745 chars standing as the
  closure head left it, its re-patch
  standing at the final head; the review
  comment standing at 1,941 chars
  carrying its addressed form (Addressed
  in commit 7eba670) from the first
  amendment poll; no new review stood at
  that head; and the amendment head's
  hosted runs stood settling at the
  first poll (eighteen runs listed) and
  stood at twenty, nineteen completed
  success with the CodeRabbit run
  completed neutral, at the third poll.
  The placeholder scan (scan27.py, its
  dash and placeholder halves each
  proven on a planted control) stood
  clean over the item texts as staged at
  each head, over the body as composed
  at each head, over the amended draft
  and form, over the completion texts,
  and over the gate report, its banks
  standing at scan27_slice.out,
  scan27_body.out, scan27_amendment.out,
  scan27_completion.out,
  scan27_body_final.out, and
  scan27_gate_final.out; the poll
  censuses (the printed census, the
  check runs, and the PR object) stand
  banked at every hand under per-poll
  filenames, and no run figure in any
  shipped text rests on an unbanked
  census. The environmental events stand
  each in its own clause: the codespace
  start probe stood refused at HTTP 402
  (UH-170); the base gate run stood
  queued for the build slot behind the
  fleet's gates from its launch at
  2026-12-20T03:45:19Z to its
  acquisition at 2026-12-20T04:14:30Z,
  twenty-nine minutes, and this lane
  kept the run queued in its place
  rather than bypass the slot; the
  split's battery11 unit failed its
  first two tries on this lane's own
  setup fault, the copied file set
  omitting battery10_copy.py, which
  battery11 imports, the copy landed
  from the Round 26 scratch before the
  third try ran whole at the standing
  figures (UH-169); a service restart
  interrupted this lane's monitoring
  call in the minutes after the base
  gate's completion at
  2026-12-20T04:18:17Z, no run of this
  round standing in flight at it and
  every bank standing verified on disk
  after it; the amendment push's first
  attempt failed on this lane's own
  script defect, a keyword argument the
  API helper does not take, after its
  tree and commit objects stood created
  and before the branch ref moved, the
  corrected script's first re-run stood
  refused at a transient 401 Bad
  credentials on its first blob upload
  with its rate check standing passed,
  and its second re-run landed the
  identical content-addressed objects
  and moved the ref, the chain carrying
  one amendment commit, that re-run's
  tool call timing out at the dispatch
  level after the push had landed with
  its output bank standing complete
  (push27_amendment_retry.out); and the
  copied scripts' stale strings stood in
  this round's banks as text only, the
  figures standing as this round's:
  pairing27.log's second check line
  labeled for Round 26's base tree, the
  base split's trailer reading SPLIT26
  DONE, gate_base_run27.out's trailer
  reading GATE_BASE_RUN26_DONE, the head
  split's trailer reading SPLIT25-HEAD
  DONE, head_chain27.out's trailer
  reading HEAD_CHAIN26_DONE, and the
  quickstart bank standing under its
  copied name logs/quickstart26.out with
  its comparison snippet standing broken
  on its own stale identifier, the
  captures' byte-identity standing
  verified at this lane's hand by direct
  comparison instead. The head half of
  the regression stands complete: the
  head split mirrored the base split
  (battery27 in its extended form at 29
  of 29 with HX, battery28 at 10 of 10
  with JX, battery26 in its extended
  form at 32 of 32 with GX, battery25 in
  its extended form at 28 of 28 with FX,
  battery24 in its extended form at 77
  of 77 with CX, battery23 in its
  extended form at 43 of 43 with AX,
  battery22 in its extended form at 33
  of 33 with WX, battery23 as copied at
  FAILURES: 30, battery11-head at 17
  PASS with W2, X989, and X990 failing,
  battery10-head at ALL PASS, batteries
  12 to 21 whole at their standing
  figures), every head unit standing
  SUCCESS on its first try
  (logs/exits-split27-head.txt at 2,257
  bytes), the head differential stood at
  15 cases, 134 steps, and 18 failures
  confined to its help and parse errors
  section with DIFF_EXIT 1, its body
  byte-identical to the base
  differential's past the header hash
  lines and the harness at its standing
  hash, and the Quickstart captures at
  the two trees stood at 1,687 bytes
  each, byte-identical to each other and
  to Round 26's banked capture, verified
  by direct comparison at this lane's
  hand. The negatives stand in full: the
  codespace route stood refused and both
  gates ran by the local fallback; the
  launch divergence stood measured and
  unrepaired, carried by name to UH-139;
  no README change rides this round,
  item 3 standing PASSING in its settled
  form and carried not repaired, and
  UH-54 standing settled by UH-138 and
  carried by name; and the merge act
  stands the queue's and the owner's,
  not this lane's, one /trunk merge
  comment standing charged to this
  lane's gate after the final head's
  polls.

## Round 28. The PR 56 read-back in the remedy's form, the standing regression, the gate, the celled mcp-config boundaries, the mcp server surface, the closure

- UH-174. Round 28 opens with the
  read-back of PR 56 (refine/uh-round27,
  four commits on main 3dfc6131: slice
  1e96d5b4 at tree dbc3b9b4 carrying
  UH-168 to UH-172, closure 5df2a417 at
  tree 8025c464 carrying UH-173 in
  closure form, amendment 7eba670c at
  tree 7594fe5d carrying the UH-171
  correction, completion 071cefec at
  tree 5a85f0b0 carrying UH-173 in full
  form with UH-170 amended and UH-171
  and UH-172 restated), read back whole
  at this round's first hand through the
  API (fetch_readback28.py), the banks
  standing in the lane's scratch
  (uh28-scratch: pr56.json,
  prbody28_readback.txt, squash56.json,
  pr56_commits.json, pr56_comments.json,
  pr56_reviews.json,
  pr56_reviewcomments.json,
  pr56_checkruns_finalhead.json,
  pr56_checkruns_squash.json, the
  recursive tree reads
  tree28_base_06549212.json,
  tree28_slice_dbc3b9b4.json,
  tree28_closure_8025c464.json,
  tree28_amendment_7594fe5d.json, and
  tree28_completion_5a85f0b0.json, and
  every censused comment's text banked
  whole under per-form readback
  filenames), every figure below
  verified at this hand against the
  API's own answers. PR 56 stands
  closed, merged 2026-12-20T05:51:03Z as
  squash 1274179f, single parent
  3dfc6131, its tree 5a85f0b0 identical
  to the completion's tree; its body
  stands at 36,249 chars, standing as
  the lane's final body (26,457 chars,
  banked at
  uh27-scratch/body27_final.md) plus the
  owner's completion record appended,
  the two verified byte-equal at this
  hand with the record taken from the
  owner's own text
  (uh28-owner/record27.txt) under the
  substitutions the owner's closeout and
  repair applied (TREEFULL2 read as the
  full tree, MERGESHA read as 1274179f),
  and one bare TREEFULL token standing
  in the record's completion-tree slot
  as the owner posted it, the tree
  itself standing verified at 5a85f0b0
  by this read-back's own reads. Four
  issue comments stand: the Trunk note
  (7880492889, created
  2026-12-20T04:30:03Z) at its 227-char
  merged form, updated
  2026-12-20T05:51:04Z, banked at the
  Round 27 lane's post-landing hands
  (uh27-scratch,
  comment27_landed4_7880492889.md and
  comment27_landed5_7880492889.md) and
  at its red team's hand
  (uh27-reviews/rt,
  rt_pr56_issue_comments.json), and
  byte-equal at this hand to the last of
  those banks; the CodeRabbit shell
  (7880493990) at 11,727 chars in its
  landed form (updated
  2026-12-20T05:35:40Z, under Run ID
  02b22e56-9ef3-4dd4-8cce-32ae77ab59a4,
  Merge Risk Minimal); the merge comment
  (7881330806, 12 chars, the bare /trunk
  merge, posted 2026-12-20T05:41:17Z);
  and the owner's landing comment
  (7890832711, 2,703 chars, created
  2026-12-20T17:03:11Z and updated
  17:04:52Z), byte-equal to the owner's
  comment27.txt under the same
  substitutions. One review stands
  (6428345042, COMMENTED, 4,848 chars,
  at the closure commit 5df2a417) with
  one review comment (4991381625, 1,941
  chars at its addressed form, carrying
  the addressed form of the round's one
  Minor finding), each byte-equal to its
  landed bank at this hand. The hosted
  runs stand accounted: the check-run
  census at the final head stands at
  twenty-one runs at this read-back, all
  completed success, the twenty-first
  named Trunk Merge Queue (main) and
  standing as the queue's own run; the
  census at the squash stands at
  thirteen runs, all completed success;
  and Round 27's five post-landing polls
  stand discharged in the lane's account
  (the note at 403 chars before the
  merge comment, at 137 chars in its
  queued form at the first two landed
  polls, at 206 in its in-progress form
  at the third, and at 227 in its merged
  form at the fourth and fifth; the
  shell standing at 11,727; the body
  standing at 26,457). The gate stands
  resolved in one line: the codespace
  probe refused at HTTP 402 on the
  billing disallowance and both gates
  ran green whole by the local
  build-slot fallback, the two gated
  binaries byte-identical
  (cs_probe27.log;
  flock_hold_test27.log;
  logs/gate-base27-local.log;
  logs/gate-head27-local.log). The three
  verdicts stand: spec APPROVE WITHHELD
  with one Major and one Minor;
  standards APPROVE WITHHELD with one
  Minor; red team APPROVE WITHHELD with
  one Minor. Three statements owed from
  Round 27 stand discharged here, each
  in one line. The amendment and
  completion commits each carry
  mode-only entries on install.sh,
  packaging/homebrew/render-formula.sh,
  and scripts/media/render_assets.py
  (100755 to 100644 at the amendment,
  restored at the completion, blobs
  identical throughout, verified at this
  hand by the recursive tree reads
  banked above) against the shipped
  claim of CONTRACT.md alone at each
  commit, the excursion standing in no
  shipped text. The completion push's
  first attempt stood refused at a
  transient 401 on a blob upload and its
  re-run landed the completion whole,
  that event standing in the body and in
  the gate report but in no clause of
  UH-173. The differential run's tool
  call timed out at the dispatch level
  after its log had fully landed at
  8,740 bytes, that event standing in
  the gate report's Negatives alone, in
  no clause of UH-173 and nowhere in the
  body.

- UH-175. The standing regression stands
  re-run whole at the base build (main
  1274179f's tree extracted blob by blob
  with every git id verified,
  extract28.out; the pairing re-verified
  at this hand, pairing28.log: the
  driven oracle copy standing at its own
  commit 03658d9's tree ffa48f27, 22
  blobs against the API's tree read with
  0 mismatches, and the extracted base
  tree at 109 blobs against the live
  main tree 5a85f0b0 with 0 mismatches,
  PAIRING OK on the first pass). The
  base split stands whole
  (logs/exits-split28.txt, 2,242 bytes,
  every unit SUCCESS; launched
  2026-12-20T17:36:05Z, SPLIT28 DONE
  17:45:46Z): battery10 ALL PASS (235
  rules, 24 tapes, 5,276 events, 42,941
  observations, the document at
  8,181,065 bytes); battery11 standing
  at 17 PASS with X989, X990, and W2
  failing in their standing forms, the
  unit on its first try; battery21 on
  two tries (its first try failed with
  FAILURES: 5, the one failing label
  read at this hand from that try's log
  before the runner's standing overwrite
  was Z14-mixed2-40-splices, and its
  second try passed whole) and every
  other unit on its first try; batteries
  12 to 19 each standing at FAILURES: 0;
  battery20 passing 16 of 16 with YX (18
  landed documents compared); battery21
  passing 31 of 31 with YX; battery22
  ext passing 33 of 33 with WX;
  battery23 ext passing 43 of 43 with
  AX; battery24 ext passing 77 of 77
  with CX; battery25 ext passing 28 of
  28 with FX; battery26 ext passing 32
  of 32 with GX; battery27 ext passing
  29 of 29 with HX; battery28 ext
  passing 26 of 26 with JX (the
  extension celled at UH-177); battery29
  passing 14 of 14 with LX (the fresh
  surface celled at UH-178); and
  battery23 in its Round 22 form
  standing at FAILURES: 30. The oracle's
  own suite stands run by hand outside
  the split runner on Rounds 19 and 20's
  pattern and passed 28 tests at the
  first try (logs/oracle-suite.log). The
  base differential stands run on the
  gated base build
  (logs/differential-base.log, 8,740
  bytes): 15 cases, 134 steps, 18
  failures confined to the help and
  parse errors section, DIFF_EXIT 1, the
  harness standing at sha256 110042d6
  before the run and after it
  (logs/harness-hash28-before.txt,
  logs/harness-hash28-after.txt),
  unmodified, and its body
  byte-identical to Round 27's banked
  base differential past the header hash
  lines. The base Quickstart capture
  stands at 1,687 bytes
  (qs-cell/capture.txt, QS_EXIT 0),
  byte-identical to Round 27's banked
  capture by direct cmp at this hand.
  The head half stands complete: the
  head split stands whole
  (run_batteries28_head.sh;
  logs/exits-split28-head.txt, 2,257
  bytes, every unit SUCCESS on its first
  try, the runner's trailer standing at
  SPLIT25-HEAD DONE in its copied
  script's stale string, a bank-text
  artifact standing as text only):
  battery10-head ALL PASS;
  battery11-head at 17 PASS with W2,
  X989, and X990 failing in their
  standing forms; batteries 12 to 19
  each at FAILURES: 0; battery20-head
  passing 16 of 16 with YX;
  battery21-head passing 31 of 31 with
  YX; battery22-head ext passing 33 of
  33 with WX; battery23-head ext passing
  43 of 43 with AX; battery24-head ext
  passing 77 of 77 with CX;
  battery25-head ext passing 28 of 28
  with FX; battery26-head ext passing 32
  of 32 with GX; battery27-head ext
  passing 29 of 29 with HX;
  battery28-head ext passing 26 of 26
  with JX; battery23 in its Round 22
  form at FAILURES: 30; and
  battery29-head passing 14 of 14 with
  LX, run by hand outside the head
  runner (logs/battery29-head.log)
  because the head runner as adapted to
  this round carried no battery29 unit,
  its insertion standing missed against
  the head runner's own unit order, the
  omission standing as this lane's
  composition fault and its cure
  standing as the hand run at the same
  figures on the gated head build. The
  head differential stands at 15 cases,
  134 steps, 18 failures confined to the
  help and parse errors section,
  DIFF_EXIT 1
  (logs/differential-head.log, 8,740
  bytes), the harness at sha256 110042d6
  before and after, unmodified, and its
  body byte-identical to the base
  differential's past the header hash
  lines. The Quickstart captures at the
  two trees stand at 1,687 bytes each
  (logs/quickstart28.out, QS_EXIT 0 and
  QS_HEAD_EXIT 0), the base capture
  byte-identical to Round 27's banked
  capture and the head capture
  byte-identical to the base, both
  comparisons standing in the runner's
  own rewritten snippet with its path
  variables defined in its own text. The
  launch divergence stands carried BY
  NAME to UH-139, measured at both
  builds and unrepaired: battery23 in
  its Round 22 form standing at
  FAILURES: 30 at each build, the
  differential's 18 failures confined to
  the help and parse errors section at
  each build, and battery11's W2 failing
  in its standing form at each build
  (help on stdout at exit 0 where the
  twin form contracts the refusal).

- UH-176. The gate stands resolved in
  Round 21's fallback form. The
  codespace probe stands banked: one
  start attempt of
  unheard-build-gpwpqq576j7fwwg4 at
  2026-12-20T17:31:24Z
  (cs_probe28_instant.txt) refused at
  exit 1 with HTTP 402, the account
  billing disallowance standing in its
  banked words (cs_probe28.log, 286
  bytes), the same refusal as Rounds 21
  to 27; no second attempt stands made.
  Both gates therefore run by the local
  build-slot fallback. The gate scripts'
  flock lines stand verified at this
  lane's hand before the first run
  inside gate_base_run28.sh's single
  acquisition (the corrected descriptor
  form, descriptor 200 opened on the
  lock file and flock -x 200, against
  Round 23's defective-line fault
  standing as the named case): hold test
  pass 1 (a second attempt in the same
  form with -n stands refused while the
  wrapper holds the slot) and hold test
  pass 2 (a fresh attempt in the same
  form acquires once the hold stands
  released), both banked at
  flock_hold_test28.log (256 bytes), the
  single acquisition spending one slot
  wait on the test and the gate
  together. The base gate stands green
  whole (logs/gate-base28-local.log,
  5,170 bytes: launched
  2026-12-20T17:31:35Z under the
  wrapper, the slot acquired at once
  with no queue standing, gate start
  17:31:35Z, gate end 17:32:51Z; cargo
  test 45 passed and 0 failed in the
  standing split of 4 unit, 7
  ergonomics, 2 mcp, 26 scoring, 5
  shapes, and 1 doc; TEST_EXIT 0,
  CLIPPY_EXIT 0, FMT_EXIT 0; the binary
  at 1,986,912 bytes, sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5),
  standing byte-identical to the copied
  Round 27 gated build the regression's
  base half started on (the two rounds'
  base trees differing in CONTRACT.md
  alone, so the build inputs stand
  identical, and this gate's run
  confirms the bytes rather than
  assuming them), and standing as the
  build the base differential, the base
  Quickstart capture, and the base
  split's gated units ran on. The head
  gate stands green whole
  (logs/gate-head28-local.log, 5,170
  bytes: launched by head_chain28.sh at
  2026-12-20T18:02:22Z,
  gate_head_local28.sh standalone under
  its own flock lines in the same
  corrected descriptor form, gate start
  18:02:22Z, gate end 18:02:57Z; cargo
  test 45 passed and 0 failed in the
  standing split of 4 unit, 7
  ergonomics, 2 mcp, 26 scoring, 5
  shapes, and 1 doc; TEST_EXIT 0,
  CLIPPY_EXIT 0, FMT_EXIT 0; the binary
  at 1,986,912 bytes, sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5),
  standing byte-identical to the base
  gate's binary and to the copied gated
  build, and standing as the build the
  head split, the head differential, and
  the head Quickstart capture ran on.
  Both gates therefore stand run green
  whole by the local fallback, and the
  codespace route stands unused on the
  banked refusal.

- UH-177. The Round 27 red team's
  sixteen agreeing shapes
  (rt_attack28_out.txt, carried by name;
  the attack banked at
  uh27-reviews/rt/rt_attack28.py, its
  banks under
  uh27-reviews/rt/mcconfigforms28_rt/)
  stand celled in battery28's standing
  surface. The attack drove battery28's
  J1 to J10 shapes' neighbourhood on
  battery20's machinery against Round
  27's base binary and the oracle and
  found sixteen further shapes agreeing
  on both arms with no file landed, none
  celled in battery28 as it stood. The
  shapes stand measured fresh at this
  round (probe28b.py, probe28b.out; the
  arms' bytes banked under
  mcconfigforms28b/): every shape at the
  attack's own figures, and all 64 bank
  files byte-identical to the red team's
  own banks at this hand. battery28
  stands extended in its own letter by
  generator and splice (gen_ext28.py,
  splice28.py; the generator verifying
  each new pin's size, each contracted
  equality against the battery's
  standing constants, and the oracle's
  refusal at every shape before
  writing): J11 cells K1 (the prefix
  spelling claude refused at exit 2 in
  the invalid-choice form, its own
  stderr bytes at 174); J12 cells K2 (an
  extra positional after codex refused
  at the top level, its stderr
  byte-equal to J6's); J13 cells K3 (an
  extra positional after cursor refused
  the same way, byte-equal to J6's); J14
  cells K4 (the long help flag before
  the client rendering J7's help text);
  J15 cells K5 (the long help flag after
  the client rendering J7's help text);
  J16 cells K6 (the short help flag
  rendering J7's help text); J17 cells
  K7 (the long version flag inside the
  subcommand refused in J5's
  required-arguments form); J18 cells K8
  (the short version flag refused the
  same way); J19 cells K9 (the separator
  alone refused in J5's form); J20 cells
  K10 (the empty client spelling refused
  in the invalid-choice form, its own
  stderr bytes at 168); J21 cells K11
  (the title-case spelling Claude-Code
  refused in the invalid-choice form,
  its own bytes at 179); J22 cells K12
  (the trailing-space spelling refused
  in the invalid-choice form, its own
  bytes at 180); J23 cells K13 (a bogus
  client after the separator refused,
  its stderr byte-equal to J4's); J24
  cells K14 (the help word after the
  separator standing as a client
  spelling and refused in the
  invalid-choice form, its own bytes at
  174); J25 cells K15 (a trailing
  separator after codex accepted, its
  snippet byte-equal to J2's); J26 cells
  K16 (an unknown long flag refused in
  J5's required-arguments form). JX
  extends to the new cells'
  recorded-stdout equalities (J14, J15,
  and J16 to J7; J25 to J2); the refusal
  cells pin their stderr bytes whole, so
  their equalities to J4's, J5's, and
  J6's bytes stand enforced by the pins
  themselves. The oracle refuses the
  subcommand whole at 117 bytes at every
  attack probe, so every new cell
  carries that same oracle arm. The
  extended battery pre-checks clean
  whole at the base build (FAILURES: 0;
  battery28_ext_precheck.out) and its
  standing subset J1 to J10 pre-checks
  clean on its own
  (battery28_subset_precheck.out), and
  the extended battery stands run gated
  at both builds in the split (UH-175),
  at 26 of 26 with JX at each. Every
  boundary class battery28's surface
  sentences state stands celled at its
  boundary by the extension: the
  spelling classes (the exact spellings
  at J1 to J3 and J8, the prefix at J11,
  the title case at J21, the trailing
  space at J22, the empty spelling at
  J20), the separator classes (J9, J19,
  J23, J24, J25), the help classes (J7,
  J14, J15, J16), the flag classes
  inside the subcommand (J17, J18, J26),
  and the extra-positional class (J6,
  J12, J13).

- UH-178. A surface Rounds 1 to 27 did
  not measure stands measured: the
  port's mcp subcommand, unheard mcp,
  UH-140's zero-dependency stdio
  JSON-RPC 2.0 Model Context Protocol
  server, exposing four strictly
  read-only tools (inspect_rules,
  score_rules, validate_tape,
  list_shapes). The freshness census
  stands verified against the CONTRACT's
  standing items at this hand: UH-140
  added the server and its four tools,
  its evidence standing in the crate's
  own test suite (tests/test_mcp.rs, the
  gate's 2 mcp tests) and in no battery;
  UH-136's argument surface (battery23)
  pins the top-level usage and help
  lines naming mcp among the five
  subcommands, name carriage only, and
  never invokes the subcommand; UH-144's
  scoping holds the additive launch
  surfaces outside the twin form; UH-172
  cells mcp-config, the server's
  configuration companion, not the
  server; batteries 10 to 25 drive the
  score subcommand, battery26 the
  inspect subcommand, battery27 the
  completions subcommand, and battery28
  the mcp-config subcommand; and no
  standing item invokes mcp or cells
  what the server answers or refuses.
  The family stands proposed in
  progress.md before any probe of the
  surface ran, its cell enumeration
  settled from the shipped source
  (src/mcp.rs) and the crate's own tests
  read at this hand; the settled
  enumeration stands at fourteen cells
  against the draft's twelve in
  progress.md, the draft's cells
  renumbered and three cells added on
  the source's own evidence (the
  unsupported-version negotiation at L2,
  the wrong-version refusal at L13, and
  the empty session at L14) before any
  probe ran, and one drafting correction
  stands on a check at this hand (the
  draft's cross-check named the server
  version 0.2.0 from UH-139's text; the
  shipped Cargo.toml stands at 0.2.1,
  verified against the base binary's own
  version line, and the proposal stands
  corrected in place). The oracle
  carries no mcp subcommand (its
  subcommands are score alone), so the
  family stands in battery28's form: the
  port's behaviour pinned byte for byte,
  the oracle's refusal of the subcommand
  pinned in its own form (exit 2, its
  invalid-choice line naming 'mcp' at
  110 bytes), the two compared cell by
  cell. The surface is driven by lines
  on stdin and answers on stdout, one
  JSON object per line, and lands no
  file: every cell runs in battery20's
  synthetic fixture directory and
  contracts on no changed entries on
  either arm. The family stands
  contracted on the exploratory probe's
  evidence (probe29.py, probe29.out; the
  arms' bytes banked under mcpforms29/):
  every session at exit 0 with empty
  stderr on the port arm, the oracle
  refusing at (2, 0, 110) at every
  session. battery29 stands at fourteen
  cells and a cross-check: L1 the
  initialize handshake requesting the
  supported non-default protocol version
  2025-06-18, the negotiated version
  echoed with the tools capability and
  the server info naming unheard at
  version 0.2.1 (164 bytes); L2
  initialize requesting an unsupported
  protocol version, the default
  2025-11-25 negotiated in the same form
  (164 bytes); L3 initialize at the
  default version, the initialized
  notification answered with silence,
  and tools/list, two answer lines for
  three input lines, the four tools with
  their titles, descriptions, input
  schemas, and annotations (2,510
  bytes); L4 ping with no handshake, the
  empty result (37 bytes); L5 tools/call
  list_shapes, the six shapes with their
  patterns and examples and the
  unmeasured policy line (2,989 bytes);
  L6 tools/call inspect_rules by
  rules_path naming the fixture cell's
  rules.md, the inspect document for the
  fixture rules (2,421 bytes); L7
  tools/call score_rules by rules_path
  and tapes_dir naming the fixture
  cell's own paths, the observations
  document for the fixture cell (2,685
  bytes); L8 tools/call validate_tape by
  tape_path naming the fixture tape,
  valid true with the tape's canonical
  digest (325 bytes); L9 tools/call with
  an unknown tool name, the protocol
  error answer (-32602, unknown tool) in
  its own form (86 bytes); L10
  tools/call inspect_rules with empty
  arguments, the tool-level error answer
  (a result carrying isError true and
  the provide-either text), distinct in
  form from the protocol error at L9
  (132 bytes); L11 a malformed line, not
  JSON, the parse error answer (-32700,
  invalid JSON, null id) (77 bytes); L12
  an unknown method, the
  method-not-found answer (-32601) (92
  bytes); L13 a request naming jsonrpc
  1.0, the invalid-request answer
  (-32600, jsonrpc must be '2.0') (83
  bytes); L14 EOF with no input at all,
  no output, exit 0. LX holds L3's tools
  named exactly as UH-140 states them,
  in the source's order, each carrying
  readOnlyHint true and openWorldHint
  false; L1's negotiated version
  standing at 2025-06-18 against L2's
  default 2025-11-25, the two answers
  differing at the version alone; L1's
  serverInfo naming unheard at version
  0.2.1; every answer line at every cell
  parsing as one JSON object carrying
  jsonrpc 2.0; L5's shapes counting six;
  L7's document carrying
  observations_version 1.0 and L6's
  inspect_version 1.0, the two CLI
  surfaces' own version lines; L6's and
  L7's structured documents standing
  equal to the documents the inspect and
  score CLI surfaces emit for the same
  fixture cell, recomputed inside the
  check; L8's digest standing equal to
  the digest L7's document cites for the
  same tape; and L9's error standing at
  code -32602 against L10's result
  carrying isError true, the protocol
  and tool error forms distinct. The
  battery pre-checks clean whole at the
  base build (FAILURES: 0;
  battery29_precheck.out) and stands run
  gated at both builds (UH-175), at 14
  of 14 with LX at each, its head run
  standing banked by hand
  (logs/battery29-head.log) as UH-175
  states.

- UH-179. Round 28 closes at 28 of 100
  on the chain of three commits (the
  slice
  753086522c285cfc5bcfb9b39f63da57c8ce4c0b
  at tree
  b217ed012a2521b68a8d6bc455fac1f771564a9b,
  the closure
  a36dfb70c8957ffd32349b59b2314b094f7995c5
  at tree
  0bf254b5c1e9f93ae19c8d3c40a1885cf23dfc3d,
  and this completion), each commit
  CONTRACT.md alone in content and in
  mode on main
  1274179f3c65e489f8d0872f04b8b5475763e432,
  every pushed tree asserted identical
  to its staging by recursive tree reads
  with modes, the pull request standing
  as PR 58. This item's step 0 account
  stands scoped to the closure head; the
  final head's account stands in the
  body's UH-179 bullet and in the gate
  report, and the post-landing hands
  stand charged to Round 29's read-back.
  Step 0 at the closure head (a36dfb70)
  stood polled three times, every form
  banked whole at every poll under
  per-poll filenames and every census
  banked under its census28 name: the
  Trunk note (7891735854) at 403 chars
  at every poll; the CodeRabbit shell
  (7891737985) at 5,584 chars still
  rendering at the first poll and
  settled at 9,369 chars at the second
  and third polls (updated
  2026-12-20T18:05:52Z), its Merge Risk
  standing Low and its autopilot
  standing at its settled form's
  checkboxId
  2708ad07-9f24-4260-9c11-7dc76a49f2e3,
  the settled form carrying no labeled
  run-configuration line; the body at
  22,416 chars as composed at the first
  poll, no append standing on it at that
  hand, and at 22,921 chars at the
  second and third polls with a 505-char
  CodeRabbit release-notes append
  standing on it past the composed text,
  the append standing cured by the
  re-patch whole at the final head; a
  CodeRabbit review stood at the second
  and third polls (6431688208,
  COMMENTED, 4,838 chars, on the closure
  commit) with one review comment
  (4994294963, 1,838 chars, on
  CONTRACT.md line 9369) carrying one
  Minor finding; and the closure head's
  hosted runs stood settling at the
  first poll (eighteen runs listed, runs
  in progress and queued among them,
  seven completed success among the
  completed) and stood at twenty, all
  completed success, at the second and
  third polls. The finding stands
  INVALID and stands dismissed silently
  in the gate report, never argued on
  the PR: it charged that UH-177's and
  UH-178's records say their batteries
  run at both builds while UH-175 defers
  the head regression to the completion,
  and its premise stood checked against
  the shipped texts before the dismissal
  stood (the two sentences carry their
  scope in the item they cite, UH-175 at
  that head stating the base half and
  charging the head half to the
  completion in its own words, and the
  body's UH-177 and UH-178 bullets and
  its readiness accounting at that head
  stating the same deferral in their own
  clauses, no shipped text at that head
  claiming the head runs had run); the
  embedded agent-prompt boilerplate in
  the review comment stood dispositioned
  on its merits against the CONTRACT
  text and never followed. No amendment
  stands in this round's chain in
  consequence, the chain standing at
  three commits. The placeholder scan
  (scan28.py, its dash and placeholder
  halves each proven on a planted
  control) stood clean over the item
  texts as staged at each head, over the
  body as composed at each head, over
  the completion texts, and over the
  gate report, its banks standing at
  scan28_slice.out, scan28_body.out,
  scan28_completion.out,
  scan28_body_final.out, and
  scan28_gate_final.out; the poll
  censuses (the printed census, the
  check runs, and the PR object) stand
  banked at every hand under per-poll
  filenames, and no run figure in any
  shipped text rests on an unbanked
  census. The environmental events stand
  each in its own clause: the codespace
  start probe stood refused at HTTP 402
  (UH-176); the extraction's first run
  landed 32 of 109 blobs before a blob
  fetch timed out at the credential
  surrogate layer, the script standing
  patched to skip blobs already verified
  on disk and its re-run completing the
  tree at 0 mismatches (extract28.out);
  the split's battery21 unit failed its
  first try with FAILURES: 5 and passed
  whole on its second, the first try's
  log standing overwritten by the retry
  in the runner's standing form and the
  one failing label read at this hand
  from that log before the overwrite
  standing as Z14-mixed2-40-splices
  (UH-175); the head runner as adapted
  to this round carried no battery29
  unit, its insertion standing missed
  against the head runner's own unit
  order, and battery29's head run stands
  banked by hand at the same figures on
  the gated head build in consequence
  (UH-175); the owner completion record
  appended to PR 56's body carries one
  bare TREEFULL token standing in its
  completion-tree slot as the owner
  posted it, the tree itself standing
  verified at 5a85f0b0 by this round's
  read-back (UH-174); and the copied
  scripts' stale strings stood in this
  round's banks as text only, the
  figures standing as this round's: the
  head split exits file's trailer
  reading SPLIT25-HEAD DONE in the
  copied head runner's standing string.
  The head half of the regression stands
  complete as UH-175 states (the head
  split mirroring the base split at
  every family, battery29-head at 14 of
  14 with LX by its hand run, the head
  differential at the base figures with
  its body byte-identical to the base
  differential's past the header hash
  lines, and the Quickstart captures at
  the two trees at 1,687 bytes each, the
  base byte-identical to Round 27's
  banked capture and the head
  byte-identical to the base). The
  negatives stand in full: the codespace
  route stood refused and both gates ran
  by the local fallback; the launch
  divergence stood measured and
  unrepaired, carried by name to UH-139;
  no README change rides this round,
  item 3 standing PASSING in its settled
  form and carried not repaired, and
  UH-54 standing settled by UH-138 and
  carried by name; and the merge act
  stands the queue's and the owner's,
  not this lane's, one /trunk merge
  comment standing charged to this
  lane's gate after the final head's
  polls.

## Round 29. The read-back of PR 58, the standing regression and the gate, the red team's twenty shapes celled, a fresh surface, and the closure.

- UH-180. PR 58 stands discharged in the
  remedy's form, drift-aware: the Trunk
  note (7891735854) at its 227-char
  merged form, banked at the Round 28
  lane's post-landing hands in
  uh28-scratch (comment28_post1.md to
  comment28_post5.md), at its red team's
  hand in uh28-reviews/rt
  (comment28_rt_7891735854.md), and at
  this round's read-back hand in
  uh29-scratch/readback29
  (comment29_readback_7891735854.md);
  merge comment 7892394321; the landing
  squash 9a45be13 at tree 45172047,
  single parent 1274179f; the owner
  completion record at body 35,313 chars
  with landing comment 7894153334, the
  body verified byte-equal at this hand
  to the lane's final body (25,741
  chars) plus the record as substituted
  (9,572 chars) and the landing comment
  verified byte-equal to its substituted
  bank at 2,377 chars; the twenty-first
  hosted run at the final head named as
  the queue's own, the final head's
  check runs standing at 21 at this
  read-back (twenty completed success,
  one completed neutral) against the
  twenty the lane's polls banked before
  the landing, and the squash's own
  check runs standing at 13, all
  completed success; the gate's
  resolution in one line: the codespace
  start probe refused with HTTP 402, the
  billing disallowance (cs_probe28.log,
  286 bytes), and both gates ran as the
  local build-slot fallback under the
  hold test (flock_hold_test28.log, 256
  bytes), the base gate's bank at
  gate-base28-local.log (5,170 bytes)
  and the head gate's at
  gate-head28-local.log (5,170 bytes),
  the binary standing at 1,986,912 bytes
  with sha256 23d668da at both gated
  builds, cargo test 45 passed and 0
  failed with TEST, CLIPPY, and FMT
  exits 0; the three verdicts one line
  each: spec fidelity APPROVE WITHHELD
  with one Minor (uh28-reviews/spec.md,
  15,553 bytes), standards APPROVE
  WITHHELD with one Minor
  (uh28-reviews/standards.md, 21,271
  bytes), red team APPROVE WITHHELD with
  one Minor (uh28-reviews/redteam.md,
  13,401 bytes). The chain stood at
  three commits, each CONTRACT.md alone
  in content and in mode: slice 75308652
  at tree b217ed01 (UH-174 to UH-178),
  closure a36dfb70 at tree 0bf254b5
  (UH-179 in closure form), completion
  4c5939bd at tree 45172047 (UH-179 in
  full form, UH-175, UH-177, and UH-178
  restated, UH-176 amended); the body
  stood at 25,741 chars at the final
  head before the owner's record; the
  one review (6431688208, COMMENTED)
  stands at 4,838 chars in the API's
  current form against the 4,841 bytes
  the lane banked at its closure polls,
  the drift standing as the lane banked
  it, and its one review comment
  (4994294963) at 1,869 chars in the
  platform's addressed form; PR 56's
  body stands at 36,281 chars with no
  token residue, verified at this hand.
  The homes claim owed from Round 28
  stands discharged in one line:
  UH-179's scoping sentence places the
  final head's step 0 account in the
  body's UH-179 bullet and in the gate
  report, and the body's bullet repeats
  that placement, the bullet carrying
  the final head's polls, its per-form
  banking, its census banking, and the
  append cure but no statement of the
  final head's runs standing (twenty
  runs, nineteen completed success with
  the CodeRabbit run completed neutral
  at every poll), which stands in the
  gate report alone, no shipped text
  stating an untrue runs figure, the
  fault standing in the placement claim,
  the class of tetlock Round 67's
  homes-claim Minor. The derivation owed
  from Round 28 stands corrected in one
  line: UH-178's settled enumeration
  states the draft's twelve cells with
  three added (the unsupported-version
  negotiation at L2, the wrong-version
  refusal at L13, and the empty session
  at L14) settling at fourteen, and
  twelve with three added settles at
  fifteen, not fourteen, a renumbering
  changing no count; the settled
  fourteen stand verified true against
  battery29.py's own table at L1 to L14,
  the draft's twelve stand nowhere
  preserved for re-counting (progress.md
  carrying the settled enumeration in
  place of the draft), so no reconciling
  part can be stated from the preserved
  record, and no measurement, cell
  figure, or disposition rests on the
  derivation, the class of retroforge
  Round 44's variant-count Minor. The
  L11 boundary class owed from Round 28
  stands discharged in one line by this
  round's celling under UH-183:
  battery29's L11 cells a non-empty
  malformed line at the parse-error
  answer (-32700), the red team's probe
  M13 having placed an empty line
  between two pings with both pings
  answered in their celled forms (37
  bytes each) and the empty line drawing
  silence, and the empty line now
  standing celled at battery29's L27
  with L11's sentence scoped to the
  non-empty malformed line in
  battery29's own text and in UH-183,
  the split stated in both, the
  behaviour orderly and cross-arm
  consistent, the form of retroforge
  Round 44's no-object Minor.

- UH-181. The standing regression stands
  whole at both builds: the pairing
  re-verified at this hand
  (verify_pairing29.py: the oracle copy
  at 22 blobs against tree ffa48f27 and
  base-tree at 109 blobs against the
  live main tree 45172047, 0 mismatches
  each, PAIRING OK on the first pass),
  and the split whole at the base build
  on the gated base build's own bytes
  (the base gate of UH-182, its binary
  byte-identical to Round 28's gated
  builds), every unit succeeding on its
  first try (logs/exits-split29.txt,
  2,243 bytes): battery10 ALL PASS (235
  rules, 24 tapes, 5,276 events, 42,941
  observations, document 8,181,065
  bytes); battery11 at 17 PASS with
  X989, X990, and W2 failing in their
  standing forms, its trailer SOME
  FAILED standing as the unit's expected
  line; batteries 12 to 19 each at
  FAILURES: 0; battery20 at 16 of 16
  with YX (18 landed documents
  compared); battery21 at 31 of 31 with
  YX; battery22 ext at 33 of 33 with WX;
  battery23 ext at 43 of 43 with AX;
  battery24 ext at 77 of 77 with CX;
  battery25 ext at 28 of 28 with FX;
  battery26 ext at 32 of 32 with GX;
  battery27 ext at 29 of 29 with HX;
  battery28 ext at 26 of 26 with JX;
  battery29 at 34 of 34 with LX in its
  extended form (UH-183); battery30 at
  16 of 16 with NX (UH-184); battery23
  in its Round 22 form at FAILURES: 30;
  the oracle's own suite at 28 passed
  (hand run, pytest with the user
  site-packages directory on PYTHONPATH;
  logs/oracle-suite.log, 99 bytes). The
  head build's half stands complete: the
  head gate (UH-182) green whole on the
  closure tree, its binary
  byte-identical to the base gate's; the
  head split whole on the gated head
  build's bytes with every unit on its
  first try
  (logs/exits-split29-head.txt, 2,473
  bytes), mirroring the base split at
  every family (battery10-head ALL PASS;
  battery11-head at 17 PASS with X989,
  X990, and W2 failing in their standing
  forms; batteries 12-head to 19-head at
  FAILURES: 0 each; battery20-head at 16
  of 16 with YX; battery21-head at 31 of
  31 with YX; battery22-head ext at 33
  of 33 with WX; battery23-head ext at
  43 of 43 with AX; battery24-head ext
  at 77 of 77 with CX; battery25-head
  ext at 28 of 28 with FX;
  battery26-head ext at 32 of 32 with
  GX; battery27-head ext at 29 of 29
  with HX; battery28-head ext at 26 of
  26 with JX; battery29-head at 34 of 34
  with LX in its extended form;
  battery30-head at 16 of 16 with NX;
  battery23 in its Round 22 form at
  FAILURES: 30 at the head build). The
  launch divergence carried BY NAME to
  UH-139 stands measured at both builds
  and unrepaired, never claimed
  repaired: battery23 in its Round 22
  form at FAILURES: 30 at both builds;
  the differential at both builds
  (logs/differential-base.log and
  logs/differential-head.log, 8,740
  bytes each) at 15 cases, 134 steps,
  and 18 failures confined to its help
  and parse errors section, DIFF_EXIT 1,
  the head's body byte-identical to the
  base's past the header hash lines and
  the base's body byte-identical to
  Round 28's banked differential past
  its header hash lines, its harness
  unmodified at sha256 110042d6 before
  and after each run; and battery11's W2
  in its standing form at both builds.
  The Quickstart captures
  (run_quickstart29.sh) stand at 1,687
  bytes at each tree, the base
  byte-identical to Round 28's banked
  capture and the head byte-identical to
  the base, the script's head half
  having failed at the base stage for
  want of the staged head tree
  (QS_HEAD_EXIT 127, its capture at 0
  bytes at that stage) and standing
  cured by the head chain's re-run in
  the script's standing form. One
  lane-side composition fact stands
  stated in the open: Round 28's head
  runner as copied to this round carried
  its battery29-head unit running
  battery28.py, the unit's name standing
  over the wrong battery's invocation,
  and its trailer at SPLIT25-HEAD DONE,
  two rounds stale; this round's head
  runner (run_batteries29_head.sh)
  carries battery28-head,
  battery29-head, and battery30-head
  units running their own batteries
  under the SPLIT29-HEAD DONE trailer,
  and both splits' trailers stand as
  this round's own strings in their
  banks.

- UH-182. This item's account stands
  scoped to exactly the banks it names.
  The gate stands in its fallback form
  on this round's banked refusal: one
  start probe of the unheard-build
  codespace
  (unheard-build-gpwpqq576j7fwwg4)
  stands refused at 2026-12-20T20:59:13Z
  with HTTP 402, the account billing
  disallowance (cs_probe29.log, 286
  bytes, its instant banked at
  cs_probe29_instant.txt, 21 bytes), and
  both gates ran as the local build-slot
  fallback in the standing form, the
  gate scripts' flock lines verified by
  hold test at this lane's hand before
  the first run (flock_hold_test29.log,
  256 bytes: PASS 1, a second attempt in
  the corrected descriptor form
  (descriptor 200 opened on
  ~/workspace/retro-line/build-slot.lock,
  flock -x 200) refused while the base
  gate wrapper's single acquisition
  stood held; PASS 2, a fresh attempt in
  the same form acquiring after release,
  that attempt having waited behind
  another lane's hold on the shared
  slot, this wrapper's own hold standing
  released before it). The base gate ran
  under that single acquisition
  (gate_base_run29.sh, its run banked at
  logs/gate_base_run29.log, 21 bytes;
  gate-base29-local.log, 5,170 bytes)
  from 2026-12-20T21:10:49Z to
  21:13:26Z, the slot acquired at once:
  cargo test 45 passed, 0 failed (4
  unit, 0 binary unit, 7 ergonomics, 2
  mcp, 26 scoring, 5 shapes, 1 doc),
  TEST_EXIT 0, CLIPPY_EXIT 0, FMT_EXIT
  0, the gated base binary standing at
  1,986,912 bytes with sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5,
  byte-identical to Round 28's gated
  builds at both rounds' gates and to
  the copy this round's probes and
  regression drove before the gate
  confirmed it. The head gate ran
  standalone on the closure tree
  (gate_head_local29.sh;
  gate-head29-local.log, 5,170 bytes)
  from 2026-12-20T21:58:12Z to
  21:59:48Z, green whole in the same
  figures (cargo test 45 passed, 0
  failed in the standing split,
  TEST_EXIT 0, CLIPPY_EXIT 0, FMT_EXIT
  0), its binary standing byte-identical
  to the base gate's at 1,986,912 bytes
  and sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5.
  If the codespace probe ever clears,
  the gates rerun there under the
  rotation rule and this item states the
  runs whole.

- UH-183. The Round 28 red team's twenty
  attack shapes on the mcp server
  surface stand celled in the standing
  surface: battery29 stands extended
  from its standing fourteen cells to
  thirty-four (gen_ext29.py; the
  standing form preserved at
  battery29_standing_form.py in
  uh29-scratch), cells L15 to L34
  celling M1 to M20 in the red team's
  own order, contracted on this round's
  probe (probe29b.py, logs/probe29b.log;
  banks under mcpforms29b/) standing
  byte-identical to the red team's banks
  under uh28-reviews/rt/mcpforms29_rt/
  at both arms before the splice, every
  cell contracted on no changed entries
  on either arm, the oracle's refusal of
  the subcommand pinned in its own form
  at every cell. The red team's bank
  rt_attack29_out.txt stands carried by
  name, its twenty shapes' figures
  standing as the probe reproduced them:
  L15 (M1) a batch array standing as one
  line answered with the invalid-request
  error (-32600, request must be a JSON
  object, null id, 94 bytes); L16 (M2) a
  request carrying no method (-32600,
  missing string method, its id
  standing, 83 bytes); L17 (M3) a ping
  carrying no id standing as a
  notification, answered with silence;
  L18 (M4) a string id echoed in ping's
  empty result (41 bytes); L19 (M5) an
  explicit null id (-32600, invalid
  request id, the id standing null, 83
  bytes), its message distinct from
  L15's form; L20 (M6) two initialize
  requests in one session, each answered
  in its own negotiated form (328
  bytes); L21 (M7) validate_tape with
  the tape carried inline as an object,
  valid true with the digest, byte-equal
  to L8's answer (325 bytes); L22 (M8)
  inspect_rules with the rules carried
  inline as Markdown, byte-equal to L6's
  answer (2,421 bytes); L23 (M9)
  score_rules with empty arguments, the
  tool-level error answer, byte-equal to
  L10's (132 bytes); L24 (M10)
  tools/call carrying no params (-32602,
  missing tool name, 79 bytes); L25
  (M11) tools/list with no handshake
  answered whole (2,346 bytes); L26
  (M12) the same ping standing twice in
  one session, answered twice in the
  same form (74 bytes); L27 (M13) a
  ping, an empty line, and a ping, two
  answers standing for three lines with
  the empty line drawing silence (74
  bytes); L28 (M14) a ping line padded
  with spaces standing read as the ping,
  byte-equal to L4's answer (37 bytes);
  L29 (M15) initialize with empty params
  negotiating the default form,
  byte-equal to L2's answer (164 bytes);
  L30 (M16) initialize with no params,
  byte-equal to L29's and L2's (164
  bytes); L31 (M17) an unknown
  notification answered with silence;
  L32 (M18) list_shapes with a bogus
  argument standing answered whole,
  byte-equal to L5's answer (2,989
  bytes); L33 (M19) a bare scalar line
  answered with L15's invalid-request
  form, byte-equal to it (94 bytes); L34
  (M20) a CRLF-terminated ping,
  byte-equal to L4's answer (37 bytes).
  The L11 boundary class stands
  discharged by celling, the charged
  form this round chose: battery29's L11
  sentence stands scoped to the
  non-empty malformed line in the
  battery's own text, and the empty line
  stands celled at L27, the split stated
  in battery29's docstring and here,
  every boundary class the surface's
  sentences state standing celled at its
  boundary (the malformed-line class
  split at L11 and L27; the id classes
  at L17 (absent), L19 (null), L18
  (string), and the numeric ids
  throughout; the batch and scalar line
  classes at L15 and L33; the params
  classes at L24, L29, and L30; the
  line-ending classes at L28's padding
  and L34's CRLF). LX extends to the
  extension's own equalities, checked
  against the pinned constants
  themselves (L26's bytes standing as
  L4's answer twice over; L27's first
  answer byte-equal to L4's with its
  answer count at two for three input
  lines; L20's first answer byte-equal
  to L1's; and the byte-equalities the
  cells above state). The extension
  pre-checks clean whole at the base
  build (FAILURES: 0) and runs gated at
  both builds in the splits (UH-181:
  battery29 at FAILURES: 0 at the base
  build, battery29-head at FAILURES: 0
  at the head build). The probe's own
  first form stands stated in the open:
  its request ids and its oracle
  environment diverged from
  rt_attack29.py's constructions on four
  shapes and the oracle arm before the
  replication stood exact, the
  divergence standing in the probe's
  construction and not in the surface,
  the corrected probe standing as the
  banked form. The extension generator's
  first splice likewise stood broken at
  this hand (its label arithmetic
  standing one short, the last cell's
  constant undefined) and stands
  repaired and re-run from the preserved
  standing form before any run stood on
  the extension, the repaired battery
  standing as the banked form.

- UH-184. A surface Rounds 1 to 28 did
  not measure stands measured: the mcp
  subcommand's own argument surface, the
  argv the port's argument parser hands
  unheard mcp before the server starts.
  The freshness census stands verified
  against the CONTRACT's standing items
  at this hand: UH-140 added the
  subcommand with its parser spec
  standing in the shipped source
  (src/cli.rs: the mcp spec carries no
  positionals and the help option alone)
  and its help text in src/helptext.rs,
  its evidence standing in the crate's
  own test suite and in no battery;
  UH-136's argument surface (battery23)
  pins the top-level usage and help
  lines naming mcp among the five
  subcommands, name carriage only, and
  never invokes the subcommand with an
  argument of its own; UH-144's scoping
  holds the additive launch surfaces
  outside the twin form; UH-172 cells
  the mcp-config subcommand's argument
  surface and UH-177 extends it
  (battery28), each for that subcommand;
  battery26 cells the inspect
  subcommand's argument forms and
  battery27 the completions
  subcommand's; UH-178 (battery29)
  invokes mcp bare at every cell and
  cells what the server answers on
  stdin, never handing the subcommand an
  argument; and no standing item hands
  mcp an argument or cells what it
  renders or refuses on one. The family
  stands proposed in progress.md before
  any probe of the surface ran, its cell
  enumeration written from the
  instrument's own cell table at
  drafting time and settled on the
  exploratory probe's evidence
  (probe30.py, logs/probe30.log; the
  arms' bytes banked under mcpargs30/).
  The oracle carries no mcp subcommand
  (its subcommands are score alone) and
  refuses the invocation whole at its
  argument parser before any argument of
  the subcommand's is read, so the
  family stands in battery28's form: the
  port's behaviour pinned byte for byte,
  the oracle's refusal of the subcommand
  pinned in its own form (exit 2, empty
  stdout, its invalid-choice line naming
  'mcp' at 110 bytes), the two compared
  cell by cell. The surface lands no
  file: every cell runs in battery20's
  synthetic fixture directory with a
  ping transcript on stdin (a refusing
  or rendering parser never reads it;
  the one accepting form answers it) and
  contracts on no changed entries on
  either arm. battery30 stands at
  sixteen cells and a cross-check: N1
  the long help flag rendering the mcp
  help text whole on stdout at exit 0
  (the usage line, the server
  description line, and the options
  block, 156 bytes); N2 the short help
  flag rendering the same text; N3 an
  extra positional refused at exit 2 in
  the top-level unrecognized-arguments
  form, the top-level usage line
  standing at its head and the argument
  named (118 bytes); N4 the long version
  flag inside the subcommand refused in
  the same form (122 bytes); N5 the
  short version flag refused in the same
  form (115 bytes); N6 an unknown long
  flag refused in the same form (120
  bytes); N7 an unknown short flag
  refused in the same form (115 bytes);
  N8 the separator alone standing
  accepted, the server answering the
  ping in battery29's L4 form (37
  bytes); N9 a positional after the
  separator refused in N3's form,
  byte-equal to it; N10 the help flag
  before an extra positional rendering
  the help text, the help firing first;
  N11 the help flag after an extra
  positional rendering the same text;
  N12 the long help flag with a glued
  value refused at exit 2 in the
  ignored-explicit-argument form under
  the mcp usage line (94 bytes); N13 the
  short help flag with a glued value
  refused in the same form, byte-equal
  to N12's refusal; N14 the abbreviated
  long help spelling standing accepted,
  rendering the help text (battery26's
  G17 standing as the family's precedent
  for an accepted abbreviation at
  another subcommand, this cell standing
  as mcp's own); N15 the empty-string
  argument refused in the
  unrecognized-arguments form, its name
  standing empty (113 bytes); N16 the
  subcommand's own name standing as its
  positional refused in the same form
  (116 bytes). NX holds N1, N2, N10,
  N11, and N14 byte-equal; N9's refusal
  byte-equal to N3's; N13's byte-equal
  to N12's; N8's answer byte-equal to
  battery29's L4 answer; and every
  refusal standing at exit 2 with empty
  stdout. The battery pre-checks clean
  whole at the base build (FAILURES: 0)
  and runs gated at both builds in the
  splits (UH-181: battery30 at FAILURES:
  0 at the base build, battery30-head at
  FAILURES: 0 at the head build).

- UH-185. Round 29 closes at 29 of 100
  on the chain of three commits (the
  slice
  c8b08aaeabb668330510c42494d382b2d0a535b2
  at tree
  66073e08b128e5e1f6a91de2454775c81a31d0b6,
  the closure
  ae699ab3192788ddfb7e1a7cd9fad9498dad26f3
  at tree
  d3fe6e5c0180a524ddaacccbf950dad5682f0e74,
  and this completion), each commit
  CONTRACT.md alone in content and in
  mode on main
  9a45be13d06808415059a76ae37fc7b3d47c819a,
  every pushed tree asserted identical
  to its staging by recursive tree reads
  with modes, the pull request standing
  as PR 60. This item's step 0 account
  stands scoped to the closure head; the
  final head's account stands in the
  body's UH-185 bullet and in the gate
  report, and the post-landing hands
  stand charged to Round 30's read-back.
  Step 0 at the closure head (ae699ab3)
  stood polled three times, every form
  banked whole at every poll under
  per-poll filenames and every census
  banked under its census29 name: the
  Trunk note (7895205582) at 403 chars
  at every poll; the CodeRabbit shell
  (7895207672) standing absent at the
  first poll and settled at 11,803 chars
  at the second and third polls (updated
  2026-12-20T21:53:15Z), carrying no
  actionable comments in its own words
  (No actionable comments were generated
  in the recent review), its Merge Risk
  standing Minimal, its Run ID
  2712c739-3ae2-450d-969a-0a60fc808b0f
  standing on its labeled Run ID line,
  and its autopilot standing at
  checkboxId
  2708ad07-9f24-4260-9c11-7dc76a49f2e3;
  the body at 23,771 chars as composed
  at the first poll, no append standing
  on it at that hand, and at 24,151
  chars at the second and third polls
  with a 380-char CodeRabbit
  release-notes append standing on it
  past the composed text, the append
  standing cured by the re-patch whole
  at the final head; no CodeRabbit
  review and no review comment stood at
  the closure head at any poll, so no
  finding stood for disposition at that
  head; and the closure head's hosted
  runs stood settling at the first poll
  (eighteen runs listed, seven completed
  success among the completed, the rest
  in progress or queued) and stood at
  twenty, all completed success, at the
  second and third polls. No amendment
  stands in this round's chain in
  consequence, the chain standing at
  three commits. The placeholder scan
  (scan29.py, its dash and placeholder
  halves each proven on a planted
  control, the dash control holding both
  dashes) stood clean over the item
  texts as staged at each head, over the
  body as composed at each head, over
  the completion texts, and over the
  gate report, its banks standing at
  logs/scan29_slice.log,
  logs/scan29_body.log,
  logs/scan29_completion.log,
  logs/scan29_body_final.log, and
  logs/scan29_gate_final.log; the poll
  censuses (the printed census, the
  check runs, and the PR object) stand
  banked at every hand under per-poll
  filenames, and no run figure in any
  shipped text rests on an unbanked
  census. The environmental events stand
  each in its own clause: the codespace
  start probe stood refused at HTTP 402
  (UH-182); the hold test's PASS 2
  attempt waited behind another lane's
  hold on the shared build slot, this
  wrapper's own hold standing released
  before the attempt, both passes
  standing banked (UH-182); probe29b's
  first form diverged from the red
  team's banks on four shapes and the
  oracle arm and stands replicated exact
  as the banked form (UH-183); the
  extension generator's first splice
  stood broken at its label arithmetic
  and stands repaired from the preserved
  standing form before any run stood on
  the extension (UH-183); the Quickstart
  script's head half failed at the base
  stage for want of the staged head tree
  and stands cured by the head chain's
  re-run (UH-181); Round 28's head
  runner as copied carried its
  battery29-head unit running
  battery28.py and its trailer at
  SPLIT25-HEAD DONE, and this round's
  head runner stands repaired at this
  lane's hand (UH-181); and the copied
  push scripts' commit messages stood at
  Round 28's item numbers in the copied
  files and stand corrected at this hand
  before the pushes, the pushed commits'
  messages standing as this round's own.
  The head half of the regression stands
  complete as UH-181 states (the head
  split mirroring the base split at
  every family with every unit on its
  first try, battery29-head at 34 of 34
  with LX and battery30-head at 16 of 16
  with NX among them, the head
  differential at the base figures with
  its body byte-identical to the base
  differential's past the header hash
  lines, and the Quickstart captures at
  the two trees at 1,687 bytes each, the
  base byte-identical to Round 28's
  banked capture and the head
  byte-identical to the base). The
  negatives stand in full: the codespace
  route stood refused and both gates ran
  by the local fallback; the launch
  divergence stood measured and
  unrepaired, carried by name to UH-139;
  no README change rides this round,
  item 3 standing PASSING in its settled
  form and carried not repaired, and
  UH-54 standing settled by UH-138 and
  carried by name; and the merge act
  stands the queue's and the owner's,
  not this lane's, one /trunk merge
  comment standing charged to this
  lane's gate after the final head's
  polls.

## Round 30. The PR 60 read-back in the remedy's form with the one-line statement owed from Round 29 discharged in it; the standing regression with the pairing re-verified; the gate under the local build-slot fallback on the banked billing refusal; the Round 29 red team's twenty-two shapes celled in battery30 extended; the top-level parser's own remaining forms measured fresh in battery31.

- UH-186. Round 30 opens with the
  read-back of PR 60 (refine/uh-round29,
  three commits, every commit
  CONTRACT.md alone in content and in
  mode: slice c8b08aae at tree 66073e08
  on parent 9a45be13, closure ae699ab3
  at tree d3fe6e5c, completion 3c2f3c0f
  at tree cecea267), read back whole at
  this round's seating through the API,
  the bank standing under readback30/ in
  this round's scratch
  (fetch_readback30.py;
  logs/fetch_readback30.log): the PR
  stands closed and merged, its merge
  commit
  eff2869a8e1baf0a4c53cbf1692247288be4c138
  standing as main's head at this
  round's seating, single parent
  9a45be13, its tree
  cecea267d7c6b14b2a51e326ebbf4c41edc1e9c5
  identical to the completion commit's
  tree, so the landed tree is the
  reviewed tree. Its body stands at
  40,437 chars, verified byte for byte
  at this hand: the lane's final body
  (29,326 chars, body29_final.md in
  Round 29's scratch) standing as its
  prefix and the owner completion record
  appended to it standing byte-equal to
  the record as the owner banked it with
  its substitutions applied
  (record29.txt in the owner's dir for
  Round 29, the full tree substituted in
  its two TREEFULL2 slots, 11,111 chars
  as substituted), the body carrying no
  unsubstituted token of its own at this
  hand's scan (zero matches). The
  comments stand at four, each banked
  whole per form under readback30/: the
  Trunk note (comment 7895205582,
  trunk-io[bot]) at its 227-char merged
  form at this post-landing hand; the
  shell comment (comment 7895207672,
  coderabbitai[bot]) at 11,427 chars in
  the form it stands in; the merge
  comment (comment 7895898923,
  david-engelmann) at 12 chars, the text
  /trunk merge; and the owner's landing
  comment (comment 7984310722) at 2,429
  chars, verified byte-equal to its bank
  as substituted (comment29.txt with the
  full tree in its TREEFULL2 slot). No
  review and no review comment stands on
  the PR at this hand. The check runs
  stand at 21 at the final head (twenty
  completed with success, one completed
  with neutral), the twenty-first
  standing as the merge queue's own run
  (Trunk Merge Queue (main), completed
  with success) on the head it landed,
  and at 17 at the squash, all completed
  with success. PR 58's body stands read
  at this hand at 35,313 chars for token
  residue: no token of its own stands in
  it, its TREEFULL matches standing
  inside UH-174's narrative of the Round
  27 owner record's bare token, as that
  record's own account states. Round
  29's gate stands resolved in one line:
  one codespace start probe refused at
  2026-12-20T20:59:13Z (HTTP 402, the
  billing disallowance; cs_probe29.log
  in Round 29's scratch, 286 bytes) and
  both gates run whole as the local
  build-slot fallback at both builds,
  green whole, the gated binaries
  byte-identical. Its three verdicts
  stand: spec APPROVE WITHHELD with one
  Minor (uh29-reviews/spec.md, 16,267
  bytes), standards APPROVE with no
  findings (uh29-reviews/standards.md,
  10,827 bytes), red team APPROVE with
  no findings (uh29-reviews/redteam.md,
  14,501 bytes). The one-line statement
  owed from Round 29 stands discharged
  here in one line: Round 29's two
  post-landing events (the first
  post-landing poll attempt's SIGTERM
  and re-run, and the Trunk note's
  238-char submitted and 206-char
  in-progress forms standing unbanked at
  the lane's post-landing hands) stand
  in the Round 29 gate report alone, in
  no clause of UH-185 and nowhere in the
  body, against the gate report's
  Negatives claim that the lane-side
  composition events stand each in its
  own clause in UH-181, UH-182, UH-183,
  and UH-185 and in the body's
  deviations. Item 3 of the storefront
  census stands PASSING in its settled
  form at this hand, verified at this
  hand: the 180-char sentence stands
  byte-identical in the repository
  description, the Cargo.toml
  description, and README line 9
  (logs/item3_and_residue30.log). UH-54
  stands SETTLED by UH-138, carried by
  name.

- UH-187. The standing regression stands
  re-run whole on the launch base, the
  pairing re-verified at this round's
  seating (verify_pairing30.py;
  logs/pairing30.log): the oracle copy
  against its API tree ffa48f27 (the
  Python final commit 03658d9) at 22
  blobs with 0 mismatches, and the base
  tree against live main's tree
  cecea267d7c6b14b2a51e326ebbf4c41edc1e9c5
  at 109 blobs with 0 mismatches,
  PAIRING OK (the pairing bank's own
  label for the second check reads uh29
  base-tree, a stale string in the
  copied script, bank-text only). The
  base split stands whole
  (run_batteries30.sh and its
  continuation run_batteries30_cont.sh;
  logs/exits-split30.txt): every unit
  standing SUCCESS at try 1 in its
  launch (units battery12 to battery20
  in the first launch, the remaining
  units in the continuation) except
  battery21 as stated below; the split's
  first launch died to a SIGTERM at
  about sixty-seven minutes during
  battery21's retry loop, its accounting
  to that point banked at
  logs/exits-split30-part1.txt, and the
  continuation stands as the split's
  second launch in the same exits file.
  battery10 stands ALL PASS (235 rules,
  24 tapes, 5,276 events, 42,941
  observations, the document at
  8,181,065 bytes); battery11 stands at
  17 PASS with X989, X990, and W2
  failing in their standing forms (its
  trailer SOME FAILED standing as the
  unit's expected line); battery12 to
  battery20 stand each at FAILURES: 0
  (battery20's YX control over 18 landed
  documents); battery21 stands at
  FAILURES: 4, all four failures at its
  Z14 cell (the mixed2 chain at 40
  splices), both arms refusing the
  landing identically (port and oracle
  each at exit 1 with the
  cannot-write-the-observations-file
  line, the output not landing as a
  file), the overlay mount's
  atomic-rename refusal through the
  40-splice chain standing as the cause
  class the Round 29 red team documented
  at its own hand (its re-run failing
  Z14 identically while Round 29's lane
  run passed whole, corroborated by
  Round 28's byte-identical re-run); at
  this hand the failure stands
  persistent across the split runner's
  114 tries and two standalone runs
  (from this round's scratch and from
  Round 29's, logs/battery21.log), and
  the split runners stand adapted at
  this hand with the battery21 unit's
  expected tail standing at the measured
  FAILURES: 4 (run_batteries30_cont.sh
  and run_batteries30_head_cont.sh), the
  failure stated here in the open and
  never as a pass, its YX control
  standing over 38 landed documents;
  battery22 stands at FAILURES: 0 with
  its extended family at 33 of 33 with
  WX over 22 landed documents; battery23
  stands at FAILURES: 0 with its
  extended family at 43 of 43 with AX
  over 22; battery23 in its Round 22
  form (battery23_orig.py, run as
  battery23-ascopied) stands at
  FAILURES: 30, its standing measurement
  of the divergence the re-baselined
  battery23 carries; battery24 stands at
  FAILURES: 0 with its extended family
  at 77 of 77 with CX; battery25 at
  FAILURES: 0 with its extended family
  at 28 of 28 with FX; battery26 at
  FAILURES: 0 with its extended family
  at 32 of 32 with GX; battery27 at
  FAILURES: 0 with its extended family
  at 29 of 29 with HX; battery28 at
  FAILURES: 0 with its extended family
  at 26 of 26 with JX; battery29 stands
  at FAILURES: 0 at 34 of 34 with LX;
  battery30 stands extended at 38 of 38
  with NX, FAILURES: 0 (UH-189);
  battery31 stands fresh at 15 of 15
  with TX, FAILURES: 0 (UH-190). The
  differential stands measured at the
  base build (run_differential30.sh;
  logs/differential-base30.log): 15
  cases, 134 steps, 18 failures confined
  to its help and parse errors section,
  DIFF_EXIT 1, its harness unmodified at
  sha256 110042d6 (the harness hashes
  banked at
  logs/harness-hash30-before.txt and
  logs/harness-hash30-after.txt), its
  bodies byte-identical past their
  header hash lines. The Quickstart
  captures stand at 1,687 bytes
  (qs-cell/capture.txt), byte-identical
  to Round 29's banked capture. The
  oracle suite stands at 28 passed
  (logs/oracle-suite.log, the hand run
  with the user site-packages directory
  on PYTHONPATH). The launch divergence
  stands carried BY NAME to UH-139,
  measured and unrepaired, never claimed
  repaired: battery21's two-argument
  cell stands port exit 1 with the
  no-such-file line naming rules.md
  where the oracle refuses at argument
  parsing in its score usage form, and
  its missing-positional cell stands
  port exit 1 with the no-such-file line
  naming tapes.md where the oracle names
  rules as required; neither side
  repaired, the split's remaining cells
  agreeing in their standing forms. The
  head split stands whole
  (run_batteries30_head_cont.sh;
  logs/exits-split30-head.txt): every
  unit standing SUCCESS at try 1,
  battery21-head standing at its
  measured FAILURES: 4 in the same Z14
  class (both arms refusing identically,
  its YX control over 38 landed
  documents; logs/battery21-head.log),
  battery30-head at 38 of 38 with NX,
  FAILURES: 0, and battery31-head at 15
  of 15 with TX, FAILURES: 0. The
  differential stands measured at the
  head build
  (logs/differential-head.log, 8,740
  bytes): 15 cases, 134 steps, 18
  failures confined to its help and
  parse errors section, DIFF_EXIT 1, its
  bodies byte-identical past their
  header hash lines. The Quickstart head
  capture stands at 1,687 bytes
  (qs-head/capture.txt), byte-identical
  to the base capture and to Round 29's
  banked capture
  (logs/quickstart30.out).

- UH-188. This item's account stands
  scoped to exactly the gate banks it
  names: cs_probe30.log and
  cs_probe30_instant.txt (the probe),
  flock_hold_test30.log (the hold test),
  logs/gate-base30-local.log (the base
  gate), and logs/gate-head30-local.log
  (the head gate), each created by this
  round's gate runs and named with its
  size verified against the bank on disk
  at this hand. The round's one banked
  codespace start probe (cs_probe30.sh)
  stands at 2026-12-23T10:28:53Z
  (cs_probe30_instant.txt, 21 bytes):
  one ssh attempt against
  unheard-build-gpwpqq576j7fwwg4 with
  the proxy variables unset for that
  process only, refused with HTTP 402
  (usage of this codespace is currently
  disallowed, a billing issue preventing
  the start), probe exit 1, its log
  banked at cs_probe30.log (286 bytes).
  The banked probe stands as the second
  of the probe script's two runs, the
  first run's log overwritten by the
  second before it was read and the
  codespace state read between the runs
  standing Shutdown; the event stands in
  UH-191 in its own clause. On the
  refusal both gates run as the local
  build-slot fallback in the standing
  form. The gate scripts' flock lines
  (gate_base_local30.sh and
  gate_head_local30.sh, each opening
  descriptor 200 on
  ~/workspace/retro-line/build-slot.lock)
  stand verified by hold test at this
  lane's hand before the first gate run,
  inside the base gate run's single
  acquisition (gate_base_run30.sh, one
  bounded wait at about twenty-one
  minutes behind another lane's hold):
  HOLD TEST PASS 1 (a second attempt in
  the same form refused while the slot
  stood held) and HOLD TEST PASS 2 (a
  fresh attempt acquiring once the hold
  stood released), banked at
  flock_hold_test30.log (256 bytes). The
  base gate stands run under that
  acquisition (UH30_LOCK_HELD=1, the
  gate script's own flock lines standing
  in its file and skipped only because
  the slot already stood held in the
  identical form), banked at
  logs/gate-base30-local.log (4,956
  bytes): cargo test green whole at 45
  passed in the standing split (4
  library unit tests, 0 binary unit
  tests, 7 ergonomics, 2 mcp, 26
  scoring, 5 shapes, 1 doc test), clippy
  clean, fmt clean, TEST_EXIT 0,
  CLIPPY_EXIT 0, FMT_EXIT 0, the gated
  base binary at sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5
  (1,986,912 bytes), byte-identical to
  the gated builds of Rounds 28 and 29.
  The head gate stands run under its own
  flock lines on the closure tree
  (gate_head_local30.sh inside
  head_chain30.sh), banked at
  logs/gate-head30-local.log (4,957
  bytes): cargo test green whole at 45
  passed in the standing split, clippy
  clean, fmt clean, TEST_EXIT 0,
  CLIPPY_EXIT 0, FMT_EXIT 0, the gated
  head binary at sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5
  (1,986,912 bytes), byte-identical to
  the gated base binary. The gates' full
  cargo test lines stand banked in those
  logs at both builds.

- UH-189. The Round 29 red team's
  twenty-two shapes stand celled in the
  standing surfaces: battery30 stands
  extended from sixteen cells to
  thirty-eight, cells N17 to N38 celling
  the shapes of rt_attack30_out.txt (in
  the Round 29 reviews, rt/) in the red
  team's own order, contracted on this
  round's probe30b.py replicating
  rt_attack30.py's constructions exactly
  and standing byte-identical to the red
  team's banks under
  uh29-reviews/rt/mcpargs30_rt/ at both
  arms before the splice (PROBE30B
  ALL-MATCH, 88 banks;
  logs/probe30b_match.log). The eighteen
  shapes that agree with UH-184's law
  stand celled at the law's readings;
  the four that depart from the nearest
  celled pattern while falsifying no
  sentence of the law stand celled at
  their measured readings: N17 (P1,
  --ver) and N18 (P2, --versio) refused
  at exit 2 in the
  unrecognized-arguments form with the
  spelling named as typed, not expanded
  to the flag the probe's expectation
  supplied; N21 (P5, -hx) rendering the
  mcp help text whole at exit 0, the
  glued letter standing unread; N29
  (P13, --=x) refused at exit 2 in the
  ignored-explicit-argument form under
  the mcp usage line, byte-equal to
  N12's refusal. P21 and P22 stand as
  the stdin cells N37 and N38 (the
  separator alone under the blank-line
  stdin shapes, before the ping and
  after it). NX extends to the
  extension's twelve equalities (N26's
  refusal byte-equal to N15's; N29's to
  N12's; N36's to N24's; the help
  renderings at N19, N21, N22, N23, N32,
  N34, and N35 byte-equal to N1's; N37's
  and N38's answers byte-equal to N8's;
  every refusal at exit 2 with empty
  stdout). The boundary classes stand
  celled at their boundaries: the
  abbreviation class at N14, N17, N18,
  and N19 (the accepted abbreviation at
  N14 and N19, the refused version
  spellings at N17 and N18, each named
  as typed); the glued-value class at
  N12, N13, N20, and N29 (the empty
  value standing in the form at N20);
  the separator class at N8, N9, N25,
  N26, N27, N36, N37, and N38; the
  help-ordering class at N10, N11, N22,
  N23, N32, N34, and N35; the name class
  at N15, N16, N24, N28, and N33. The
  extended battery pre-checks whole
  against the base binary at 38 cells +
  NX, FAILURES: 0 and runs gated at both
  builds in the splits (UH-187:
  battery30 at FAILURES: 0 at the base
  build, logs/battery30.log;
  battery30-head at FAILURES: 0 at the
  head build, logs/battery30-head.log),
  and rt_attack30_out.txt stands carried
  by name as the shapes' bank.

- UH-190. A surface Rounds 1 to 29 did
  not measure stands measured: the
  top-level parser's own remaining
  forms, the argv standing before or
  instead of a subcommand choice. The
  freshness census stands verified
  against the CONTRACT's standing items
  at this hand: UH-136 (battery23's A1
  to A22) pins the bare invocation, the
  top-level help spellings standing
  alone (A2 and A3), the near-name scor
  (A4) and the word help standing as the
  choice (A5), and an unknown option
  standing before score's positionals
  (A11), its remaining cells standing at
  the score subcommand's own argv;
  UH-147 extends battery23 at A23 to
  A40, among them A35, the separator
  standing before a subcommand name and
  its positionals refusing in the
  per-arm invalid-choice form naming the
  separator; UH-153 extends battery23 at
  A41 to A43, the bare glued-equals
  forms standing at the top level (A41
  and A42) and the score-level glued
  form (A43); UH-139 added the top-level
  version flags themselves (printing
  unheard 0.2.0 as added; the shipped
  line now reads unheard 0.2.1) with
  their evidence standing in the crate's
  own test suite
  (tests/test_ergonomics.rs) and in no
  battery; the other subcommands' own
  surfaces stand celled for those
  subcommands (battery26 for inspect,
  battery27 for completions, battery28
  for mcp-config at UH-172 and UH-177,
  battery30 for mcp at UH-184), and
  battery29 (UH-178) cells what the mcp
  server answers on stdin; and no
  standing item cells the version flags
  standing alone in the twin form, a
  subcommand-name class beyond A4's scor
  and A5's help, an unknown flag
  standing before any subcommand, the
  separator standing alone, the named
  help flag's glued form at the top
  level, or a flag standing before a
  subcommand name. The family stands
  proposed in progress.md before any
  probe of the surface ran, its cell
  enumeration written from the
  instrument's own cell table at
  drafting time and settled on the
  exploratory probe's evidence
  (probe31.py, probe31_out.txt; the
  arms' bytes banked under
  topforms31_probe/): the proposal's T12
  (the separator standing before a
  subcommand name) stands dropped at
  settlement as A35's duplicate,
  verified against battery23's own cell
  text at this hand, and the settled
  table renumbers. The oracle carries
  the score subcommand alone at the top
  level and no version flag, so the
  family stands in battery23's per-arm
  form: each arm's behaviour pinned byte
  for byte in its own texts, the two
  compared cell by cell. The surface
  lands no file: every cell runs in
  battery20's synthetic fixture
  directory with empty stdin and
  contracts on no changed entries on
  either arm. battery31 stands at
  fifteen cells and a cross-check: T1
  the long version flag standing alone
  rendering the version line on the port
  at exit 0 (unheard 0.2.1, 14 bytes),
  the oracle refusing in its
  required-command form (94 bytes); T2
  the short version flag standing alone,
  the same pair; T3 the abbreviated long
  version spelling standing alone
  rendering the version line on the port
  (its prefix inference reaching the
  version flag), the oracle refusing in
  the same form as T1; T4 a wholly
  unknown subcommand name (bogus)
  refused on both arms at exit 2 in the
  invalid-choice form, each parser
  naming the choice over its own
  subcommand list (the port at 199 bytes
  over its five names, the oracle at 112
  bytes over its one); T5 a case-varied
  subcommand name (SCORE) refused in the
  same pair of forms, the name standing
  as typed; T6 another subcommand's
  abbreviation (inspec) refused in the
  same pair of forms (no prefix
  inference reaching a subcommand name
  on either parser); T7 a single-letter
  prefix (m) refused in the same pair of
  forms; T8 the empty-string first
  argument refused in the same pair of
  forms, its name standing empty; T9 an
  unknown long flag standing first
  (--bogus) refused on both arms in the
  required-command form (the flag
  standing unread while the missing
  command is reported; the port at 134
  bytes, the oracle at 94); T10 an
  unknown short flag standing first (-x)
  refused in the same pair of forms; T11
  the separator alone at the top level
  refused in the same pair of forms; T12
  the long help flag with a glued value
  at the top level (--help=x) refused on
  both arms in the
  ignored-explicit-argument form, each
  under its own usage line (the port at
  138 bytes, the oracle at 98); T13 the
  long help flag standing before a
  subcommand name (--help score)
  rendering each parser's top help whole
  at exit 0 (the port at 547 bytes, the
  oracle at 161), the help firing first;
  T14 the short help flag standing
  before a subcommand name (-h score)
  rendering the same pair; T15 the
  version flag standing before a
  subcommand name (--version score)
  rendering the version line on the
  port, the version firing first, the
  oracle reading the name as the
  invocation and refusing in score's
  required-arguments form (123 bytes).
  TX holds T1, T2, T3, and T15
  byte-equal on the port arm; T13 and
  T14 byte-equal on both arms; T9, T10,
  and T11 byte-equal on both arms; and
  every refusal standing at exit 2 with
  empty stdout. The battery pre-checks
  clean whole at the base build
  (FAILURES: 0) and runs gated at both
  builds in the splits (UH-187:
  battery31 at FAILURES: 0 at the base
  build, battery31-head at FAILURES: 0
  at the head build).

- UH-191. Round 30 closes at 30 of 100:
  the read-back of PR 60 in the remedy's
  form with the one-line statement owed
  from Round 29 discharged in it
  (UH-186), the standing regression run
  whole at both builds with the pairing
  re-verified and the launch divergence
  carried by name (UH-187), the gate
  under the local build-slot fallback on
  the banked billing refusal (UH-188),
  the Round 29 red team's twenty-two
  shapes celled in battery30 extended
  (UH-189), and the top-level parser's
  own remaining forms measured fresh in
  battery31 (UH-190) stand in this
  round's items. The chain stands at
  three commits, each CONTRACT.md alone
  in content and in mode, verified by
  recursive tree reads with modes at
  each push: slice 461f6cfa at tree
  e8276b90 on parent eff2869a, closure
  a4a8c375 at tree 9e6374eb, and
  completion (this commit) at the tree
  named in the body's readiness block.
  Step 0 at the closure head stands at
  three polls (poll30.py at tags c1, c2,
  and c3), per-form banking complete at
  every poll (the body, the PR object,
  every comment per form, the review and
  its review comment per form, and the
  check runs, with the poll scripts'
  census output banked at every poll
  under its per-poll filename): at c1
  the body stood at 25,132 chars as
  composed, one comment standing (the
  Trunk note 7992297314 at its 403-char
  waiting form), no review and no review
  comment, and 16 check runs (four
  completed with success, five in
  progress, seven queued); at c2 the
  body stood at 25,577 chars with
  CodeRabbit's 445-char release-notes
  summary appended (banked verbatim at
  summary_append63_c2.txt and cured by
  this completion's whole-body
  re-patch), the shell comment
  7992302269 standing at its 5,665-char
  in-progress form (its Run ID
  62b1ea45-5bc4-4fd3-a1ba-74c66b8a714e,
  from the labeled run-configuration
  line of the form that carries it), and
  19 check runs (fifteen completed with
  success, CodeQL completed with
  neutral, CodeRabbit and Analyze (rust)
  in progress, one macos-latest queued);
  at c3 the shell comment stood edited
  at 8,930 chars in its settled form,
  one review stood (6479103799,
  coderabbitai[bot], COMMENTED, 5,144
  chars) with one review comment
  (5032411553, CONTRACT.md line 11040,
  1,159 chars), and the 19 check runs
  stood at eighteen completed with
  success and one macos-latest queued.
  CodeRabbit's two findings at the
  closure head stand dispositioned in
  the gate report: the inline finding
  (review comment 5032411553) that the
  closure head's UH-190 cited
  battery31-head's FAILURES: 0 before
  UH-187 recorded it, and the review's
  additional comment that the closure
  head's UH-188 pointed to this item for
  the probe event's own clause before
  this item stood in full, both valid as
  closure-head observations and both
  cured by this completion's
  restatements (UH-187 and UH-190
  carrying the head run and its citation
  together, and this item carrying the
  probe event in its own clause below),
  with no repair amendment standing
  between the closure and the completion
  and neither finding argued on the PR.
  The round's environmental and
  lane-side events stand each in its own
  clause: the codespace probe script ran
  twice, the first run's log overwritten
  by the second before it was read, a
  stray zero-byte logs/cs_probe30.log
  from a colliding redirect at the first
  run standing removed, the codespace
  state read between the runs standing
  Shutdown, and the banked probe
  standing as the second run's (UH-188);
  verify_pairing30.py's stale uh29
  base-tree label stands in the pairing
  bank (bank-text only, no check
  affected); the battery30 extension
  generator's first draft, built from a
  shape table taken from a summary
  rather than from rt_attack30.py's
  PROBES table read at this hand,
  emitted eight false expectations (at
  N24, N26, N27, N28, N33, N36, N37, and
  N38) and the extended battery's
  pre-check failed on exactly those
  eight before any staging, the
  generator rewritten from the PROBES
  table as read and the battery standing
  at FAILURES: 0; the fresh surface's
  proposed T12 stands dropped at
  settlement as battery23's A35
  duplicate, verified against
  battery23's own cell text at this
  hand, its table renumbered to T1 to
  T15 with TX; battery21 stands at
  FAILURES: 4 at both builds, all four
  failures at its Z14 cell in the
  overlay mount's atomic-rename refusal
  class with both arms refusing
  identically, stated in UH-187 in the
  open and never as a pass, the split
  runners adapted at this hand with that
  unit's expected tail standing at the
  measured figure; the base split's
  first launch died to a SIGTERM at
  about sixty-seven minutes during
  battery21's retry loop and stands
  relaunched as the continuation, its
  first accounting banked at
  logs/exits-split30-part1.txt;
  run_differential30.sh's first
  invocation at this lane's hand failed
  on its argument form (one argument
  standing where the script takes the
  binary and the log name), no run
  standing from it, the script then run
  in its form at both builds;
  run_quickstart30.sh's first run
  produced its head capture against an
  unstaged head tree (QS_HEAD_EXIT=1,
  the capture at zero bytes), superseded
  by the script's full run at the head
  chain where both captures stand at
  1,687 bytes byte-identical; and
  CodeRabbit's summary append and the
  closure head's two forward references
  stand as stated above. This item's
  account of step 0 stands scoped to the
  closure head's polls: the final head's
  polls and the post-landing hands stand
  in the gate report and stand charged
  to the owner's read-back in its
  completion record, and no sentence in
  this item states them. The negatives
  stand in full: no poll stands at the
  slice head, the PR standing opened at
  the closure head, the slice head's
  step 0 standing as its push
  verification alone; no CodeRabbit
  review or review comment stands at the
  slice head or at any poll before c3;
  the gates ran nowhere as codespace
  gates, the probe standing refused;
  battery21's Z14 failure stands
  unrepaired and unhidden at both builds
  in its environmental class; the launch
  divergence to UH-139 stands measured
  and unrepaired; and this lane does not
  merge, the landing standing as the
  merge queue's act on this lane's one
  /trunk merge comment after the
  completion. Item 3 of the storefront
  census stands PASSING in its settled
  form (the 180-char sentence
  byte-identical in the repository
  description, the Cargo.toml
  description field, and README line 9),
  verified at this lane's hand and
  carried, not repaired; UH-54 stands
  SETTLED by UH-138, carried by name.

## Round 31. The PR 63 read-back in the remedy's form with the three one-line statements owed from Round 30 discharged in it; the standing regression with the pairing re-verified; the gate under the local build-slot fallback on the banked billing refusal; the Round 30 red team's twenty-three shapes celled in battery31 extended; the write-time output-failure surface measured fresh in battery32.

- UH-192. Round 31 opens with the
  read-back of PR 63 (refine/uh-round30,
  three commits, every commit
  CONTRACT.md alone in content and in
  mode: slice 461f6cfa at tree e8276b90
  on parent eff2869a, closure a4a8c375
  at tree 9e6374eb, completion f516da21
  at tree 68f555a8), read back whole at
  this round's seating through the API,
  the bank standing under readback31/ in
  this round's scratch
  (fetch_readback31.py;
  logs/fetch_readback31.log): the PR
  stands closed and merged, its merge
  commit
  2fbe1bcabcbe6fd172bc1d2d9ed7d18d5f880798
  standing as main's head at this
  round's seating, single parent
  eff2869a, its tree
  68f555a8c3f9db54a0f13264cc6e2d09e03d593b
  identical to the completion commit's
  tree, so the landed tree is the
  reviewed tree. Its body stands at
  43,393 chars, verified byte for byte
  at this hand: the lane's final body
  (33,082 chars, body30_final.md in
  Round 30's scratch) standing as its
  prefix and the owner completion record
  appended to it standing byte-equal to
  the record as the owner banked it with
  its substitutions applied
  (record30.txt in the owner's dir for
  Round 30, 10,311 chars as
  substituted), the body's token-name
  matches (TREEFULL2 twice and TREEFULL
  once) standing inside UH-186's
  narrative of PR 60's record
  substitutions, no unsubstituted token
  of the body's own standing at this
  hand's scan and no brace token
  standing. The comments stand at four,
  each banked whole per form under
  readback31/: the Trunk note (comment
  7992297314, trunk-io[bot]) at its
  227-char merged form at this
  post-landing hand, standing banked at
  that form at the Round 30 lane's
  landed16 and landed17 hands in
  uh30-scratch and at its red team's
  hand in uh30-reviews/rt; the shell
  comment (comment 7992302269,
  coderabbitai[bot]) at 8,099 chars in
  the form it stands in; the merge
  comment (comment 7992844256,
  david-engelmann) at 12 chars, the text
  /trunk merge; and the owner's landing
  comment (comment 8087186066) at 2,707
  chars, verified byte-equal to its bank
  as substituted (comment30.txt with the
  full tree substituted). One review
  stands on the PR (6479103799,
  coderabbitai[bot], COMMENTED, 5,144
  chars) with one review comment
  (5032411553, 1,159 chars). The check
  runs stand at 21 at the final head
  (sixteen completed with success, two
  completed skipped, one completed with
  neutral, two completed cancelled), the
  twenty-first standing as the merge
  queue's own run (Trunk Merge Queue
  (main), completed with success) on the
  head it landed, and at 13 at the
  squash (eleven completed with success,
  one completed skipped, one completed
  cancelled). PR 60's body stands read
  at this hand at 40,437 chars for token
  residue: no token of its own stands in
  it, zero matches at this hand's scan
  (logs/pr60_residue31.log). Round 30's
  gate stands resolved in one line: one
  codespace start probe refused at
  2026-12-23T10:28:53Z (HTTP 402, the
  billing disallowance; cs_probe30.log
  in Round 30's scratch, 286 bytes) and
  both gates run whole as the local
  build-slot fallback at both builds,
  green whole at 45 passed in the
  standing split, the gated binaries
  byte-identical at sha256 23d668da. Its
  three verdicts stand: spec APPROVE
  WITHHELD with two Minors
  (uh30-reviews/spec.md, 17,192 bytes),
  standards APPROVE WITHHELD with two
  Minors (uh30-reviews/standards.md,
  15,449 bytes), red team APPROVE with
  no findings (uh30-reviews/redteam.md,
  12,382 bytes). The three one-line
  statements owed from Round 30 stand
  discharged here, each in one line.
  First: Round 30's placeholder-scan
  result stands in PR 63's body
  readiness Verified alone, in no clause
  of UH-191, against the standing form
  that states the scan's result in the
  closure item itself. Second: Round
  30's gate report's final-head runs
  sentences miscount the banked censuses
  (f1 at two completed success against
  three standing; f2 at fifteen against
  thirteen, its sentence summing to
  twenty against its own stated
  eighteen; f3 and f4 at sixteen
  completed success and one macos-latest
  queued against fifteen and two), the
  true figures standing as
  census30_f1.txt to census30_f4.txt
  record them, in no clause of UH-191
  and nowhere in the body. Third: Round
  30's two runner invocation faults
  (run_differential30.sh's first
  invocation failing on its argument
  form and run_quickstart30.sh's first
  run producing its head capture against
  an unstaged head tree at zero bytes)
  stand in UH-191 and in the body's
  deviations alone, in no clause of the
  Round 30 gate report, against that
  report's Events claim that each event
  stands in all three homes. Item 3 of
  the storefront census stands PASSING
  in its settled form at this hand,
  verified at this hand: the 180-char
  sentence stands byte-identical in the
  repository description, the Cargo.toml
  description, and README line 9
  (logs/item3_31.log). UH-54 stands
  SETTLED by UH-138, carried by name.

- UH-193. The standing regression stands
  re-run whole on the launch base, the
  pairing re-verified at this round's
  seating (verify_pairing31.py;
  logs/pairing31.log): the oracle copy
  against its API tree ffa48f27 (the
  Python final commit 03658d9) at 22
  blobs with 0 mismatches, and the base
  tree against live main's tree
  68f555a8c3f9db54a0f13264cc6e2d09e03d593b
  at 109 blobs with 0 mismatches,
  PAIRING OK, the pairing standing
  re-verified on the completed
  extraction (the first pairing run at
  the second lane's hand read the base
  tree mid-extraction and printed
  PAIRING FAILED on the partial tree;
  the extraction and the pairing stand
  re-run whole to EXTRACT OK and PAIRING
  OK, the event standing in UH-197 in
  its own clause). The base split stands
  whole (run_batteries31.sh;
  logs/exits-split31.txt): units
  battery12 to battery32 standing
  SUCCESS at try 1 in the split's first
  launch (battery32 completing in that
  launch after the second lane ended),
  the completion lane's relaunch of the
  runner standing duplicated by the
  first launch's surviving runner for
  the battery23-ascopied, battery10, and
  battery11 units (the duplicate lines
  standing in the exits file), both
  runners and their in-flight units
  stopped at the completion lane's hand,
  the three units' logs removed, and a
  single third launch completing
  battery23-ascopied, battery10, and
  battery11 each at try 1 with battery32
  standing ALREADY_BANKED in it, the
  race and its cleanup standing in
  UH-197 in their own clause. battery10
  stands ALL PASS (235 rules, 24 tapes,
  5,276 events, 42,941 observations, the
  document at 8,181,065 bytes);
  battery11 stands at 17 PASS with X989,
  X990, and W2 failing in their standing
  forms (its trailer SOME FAILED
  standing as the unit's expected line);
  battery12 to battery20 stand each at
  FAILURES: 0 (battery20's YX control
  over 18 landed documents); battery21
  stands at FAILURES: 4, all four
  failures at its Z14 cell (the mixed2
  chain at 40 splices), both arms
  refusing the landing identically (port
  and oracle each at exit 1 with the
  cannot-write-the-observations-file
  line, the output not landing as a
  file), the overlay mount's
  atomic-rename refusal through the
  40-splice chain standing as the cause
  class the Round 29 red team documented
  at its own hand, the failure stated
  here in the open and never as a pass,
  its YX control standing over 38 landed
  documents; battery22 stands at
  FAILURES: 0 with its extended family
  at 33 of 33 with WX over 22 landed
  documents; battery23 stands at
  FAILURES: 0 with its extended family
  at 43 of 43 with AX over 22; battery23
  in its Round 22 form
  (battery23_orig.py, run as
  battery23-ascopied) stands at
  FAILURES: 30, its standing measurement
  of the divergence the re-baselined
  battery23 carries; battery24 stands at
  FAILURES: 0 with its extended family
  at 77 of 77 with CX; battery25 at
  FAILURES: 0 with its extended family
  at 28 of 28 with FX; battery26 at
  FAILURES: 0 with its extended family
  at 32 of 32 with GX; battery27 at
  FAILURES: 0 with its extended family
  at 29 of 29 with HX; battery28 at
  FAILURES: 0 with its extended family
  at 26 of 26 with JX; battery29 stands
  at FAILURES: 0 at 34 of 34 with LX;
  battery30 stands at 38 cells + NX,
  FAILURES: 0; battery31 stands extended
  at 38 cells + TX, FAILURES: 0
  (UH-195); battery32 stands fresh at 10
  cells + VX, FAILURES: 0 (UH-196). The
  differential stands measured at the
  base build (run_differential31.sh;
  logs/differential-base31.log): 15
  cases, 134 steps, 18 failures confined
  to its help and parse errors section,
  DIFF_EXIT 1, its harness unmodified at
  sha256 110042d6 (the harness hashes
  banked at
  logs/harness-hash31-before.txt and
  logs/harness-hash31-after.txt,
  standing equal), its bodies
  byte-identical past their header hash
  lines. The Quickstart base capture
  stands at 1,687 bytes
  (qs-cell/capture.txt), byte-identical
  to Round 30's banked capture. The
  oracle suite stands at 28 passed
  (logs/oracle-suite.log, the hand run
  with the user site-packages directory
  on PYTHONPATH). The launch divergence
  stands carried BY NAME to UH-139,
  measured and unrepaired, never claimed
  repaired: battery21's two-argument
  cell stands port exit 1 with the
  no-such-file line naming rules.md
  where the oracle refuses at argument
  parsing in its score usage form, and
  its missing-positional cell stands
  port exit 1 with the no-such-file line
  naming tapes.md where the oracle names
  rules as required; neither side
  repaired, the split's remaining cells
  agreeing in their standing forms. The
  regression's head half stands run
  whole: the head split stands whole in
  a single launch
  (run_batteries31_head.sh, launched by
  the completion lane at
  2026-12-26T13:08:26Z, its runner
  surviving that lane's end mid-unit at
  battery24 and completing the set
  whole, SPLIT31-HEAD DONE
  2026-12-26T13:37:50Z;
  logs/exits-split31-head.txt, 2,689
  bytes), every unit standing SUCCESS at
  try 1 in that launch: battery10-head
  ALL PASS (235 rules, 24 tapes, 5,276
  events, 42,941 observations, the
  document at 8,181,065 bytes);
  battery11-head at 17 PASS with X989,
  X990, and W2 failing in their standing
  forms (its trailer SOME FAILED);
  battery12-head to battery20-head each
  at FAILURES: 0; battery21-head at
  FAILURES: 4, all four at its Z14 cell,
  both arms refusing identically, stated
  in the open and never as a pass, its
  YX control over 38 landed documents;
  battery22-head at FAILURES: 0, 33 of
  33 with WX over 22; battery23-head at
  FAILURES: 0, 43 of 43 with AX over 22;
  battery23-ascopied-head at FAILURES:
  30; battery24-head at FAILURES: 0, 77
  of 77 with CX; battery25-head at 28 of
  28 with FX; battery26-head at 32 of 32
  with GX; battery27-head at 29 of 29
  with HX; battery28-head at 26 of 26
  with JX; battery29-head at 34 of 34
  with LX; battery30-head at 38 cells +
  NX, FAILURES: 0; battery31-head
  extended at 38 cells + TX, FAILURES:
  0; battery32-head settled at 10 cells
  + VX, FAILURES: 0. The head
  differential stands at 15 cases, 134
  steps, 18 failures confined to its
  help and parse errors section,
  DIFF_EXIT 1, its harness unmodified at
  sha256 110042d6 with the before and
  after hashes standing equal
  (logs/differential-head31.log, 8,740
  bytes). The Quickstart head capture
  stands at 1,687 bytes, byte-identical
  to the base capture, which stands
  byte-identical to Round 30's banked
  capture (QS_EXIT 0, QS_HEAD_EXIT 0;
  logs/quickstart31.out, 288 bytes). The
  oracle suite stands at 28 passed at
  the base hand run, the gated binaries
  standing byte-identical at both builds
  so no second run stands.

- UH-194. This item's account stands
  scoped to exactly the gate banks it
  names: cs_probe31.log and
  cs_probe31_instant.txt (the probe),
  flock_hold_test31.log (the hold test),
  and logs/gate-base31-local.log (the
  base gate) and
  logs/gate-head31-local.log (the head
  gate), each created by this round's
  gate runs and named with its size
  verified against the bank on disk at
  this hand; this item stands amended at
  the completion on the head gate's
  account, which stands in this item's
  final sentences. The round's one
  banked codespace start probe
  (cs_probe31.sh) stands at
  2026-12-26T07:40:26Z
  (cs_probe31_instant.txt, 21 bytes):
  one ssh attempt against
  unheard-build-gpwpqq576j7fwwg4 with
  the proxy variables unset for that
  process only, refused with HTTP 402
  (usage of this codespace is currently
  disallowed, a billing issue preventing
  the start), probe exit 1, its log
  banked at cs_probe31.log (286 bytes).
  The probe script ran once at this
  hand; no second run stands and no bank
  stands overwritten. On the refusal
  both gates run as the local build-slot
  fallback in the standing form. The
  gate scripts' flock lines
  (gate_base_local31.sh and
  gate_head_local31.sh, each opening
  descriptor 200 on
  ~/workspace/retro-line/build-slot.lock)
  stand verified by hold test at this
  lane's hand before the first gate run,
  inside the base gate run's single
  acquisition (gate_base_run31.sh, one
  bounded wait at about twenty-three
  minutes behind other lanes' holds):
  HOLD TEST PASS 1 (a second attempt in
  the same form refused while the slot
  stood held) and HOLD TEST PASS 2 (a
  fresh attempt acquiring once the hold
  stood released), banked at
  flock_hold_test31.log (256 bytes). The
  base gate stands run under that
  acquisition (UH31_LOCK_HELD=1, the
  gate script's own flock lines standing
  in its file and skipped only because
  the slot already stood held in the
  identical form), banked at
  logs/gate-base31-local.log (5,222
  bytes): cargo test green whole at 45
  passed in the standing split (4
  library unit tests, 0 binary unit
  tests, 7 ergonomics, 2 mcp, 26
  scoring, 5 shapes, 1 doc test), clippy
  clean, fmt clean, TEST_EXIT 0,
  CLIPPY_EXIT 0, FMT_EXIT 0, the gated
  base binary at sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5
  (1,986,912 bytes), byte-identical to
  the gated builds of Rounds 28, 29, and
  30. The gate's full cargo test lines
  stand banked in that log at both
  builds, the head gate's in its own log
  at the completion. The head gate
  stands run in the same fallback form
  with one posture deviation, stated
  here, in UH-197, and in the body's
  final form: the head chain
  (head_chain31.sh, launched
  2026-12-26T09:58Z) stood queued on the
  build slot behind other lanes' holds
  for three hours (the slot standing
  held throughout by one lane's
  multi-launch corpus pass, /proc/locks
  read at the completion lane's hand
  naming its holder and the queue
  order), and the completion lane
  stopped the queued chain and ran the
  head gate slotless at jobs 1 (the gate
  script gate_head_local31.sh standing
  unrun in its flock form, its stages
  run in its own form and banked to its
  own log name): gate start
  2026-12-26T13:02:29Z, gate end
  13:07:54Z, TEST_EXIT 0, CLIPPY_EXIT 0,
  FMT_EXIT 0, cargo test green whole at
  45 passed in the standing split (4
  library unit tests, 0 binary unit
  tests, 7 ergonomics, 2 mcp, 26
  scoring, 5 shapes, 1 doc test) with
  the full cargo test lines banked in
  the log, the gated head binary at
  sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5
  (1,986,912 bytes), byte-identical to
  the gated base binary
  (logs/gate-head31-local.log, 5,175
  bytes). The slotless posture and the
  jobs count stand as this round's
  stated deviation from the gate
  scripts' flock form, the wait standing
  defeated at three hours before either
  was taken.

- UH-195. The Round 30 red team's
  twenty-three shapes stand celled in
  the standing surfaces: battery31
  stands extended from fifteen cells to
  thirty-eight, cells T16 to T38 celling
  the shapes of rt_attack31_out.txt (in
  the Round 30 reviews, rt/) in the red
  team's own order, contracted on this
  round's probe31b.py replicating
  rt_attack31.py's constructions exactly
  (its PROBES table imported from the
  file as read at this hand) and
  standing byte-identical to the red
  team's banks under
  uh30-reviews/rt/topforms31_rt/ at both
  arms before the splice (PROBE31B
  ALL-MATCH, 92 banks;
  logs/probe31b_match.log). The sixteen
  shapes that agree with UH-190's law
  stand celled at the law's readings;
  the seven that depart from the nearest
  celled pattern while falsifying no
  sentence of the law stand celled at
  their measured readings, with A16's
  oracle arm standing celled at its
  measured reading in the same cell: T21
  (A6, the separator standing before the
  version flag), T22 (A7, the separator
  standing before the help flag), and
  T23 (A8, the separator standing before
  an empty string) naming the separator
  itself as the invalid choice on both
  arms, the form battery23's A35 cells
  for the separator standing before a
  subcommand name standing here for what
  follows the separator in these three
  classes, the empty-string class of T23
  among them; T27 (A12, the
  triple-dashed help spelling standing
  first) and T28 (A13, the upper-case
  help spelling standing first) refused
  at exit 2 in the required-command form
  on both arms, the flag-shaped
  spellings standing unread while the
  missing command is reported; T29 (A14,
  an unknown name standing before the
  help flag) refused in the
  invalid-choice form naming the
  preceding name on both arms, the help
  flag not firing over a preceding
  unknown name, the reverse order of
  T13; T30 (A15, an unknown flag
  standing before the version flag)
  rendering the version line on the
  port, the version flag firing over the
  unknown flag before it, the oracle
  refusing in its required-command form;
  and T31's oracle arm (A16, the
  abbreviated version spelling standing
  before a subcommand name) reading past
  the spelling to the name and refusing
  in score's required-arguments form,
  T15's oracle form reached by a second
  route. TX extends to the extension's
  equalities (the version renderings
  byte-equal on the port across T1, T2,
  T3, T15, T16, T20, T24, T30, and T31;
  the top-help renderings byte-equal on
  the port across T13, T14, T17, T18,
  T32, and T37 and on the oracle across
  those cells and T38; the
  required-command forms byte-equal on
  both arms across T9, T10, T11, T27,
  T28, and T34; T21, T22, and T23
  byte-equal on both arms; T25 and T29
  byte-equal on both arms; T31's oracle
  byte-equal to T15's oracle; T24's
  oracle byte-equal to T8's oracle; T33
  byte-equal to T12 on both arms; and
  every refusal at exit 2 with empty
  stdout). The boundary classes stand
  celled at their boundaries: the
  abbreviation class at T3, T16, T17,
  T18, and T31 (the accepted long-flag
  abbreviations, each reaching the flag
  it prefixes); the glued class at T12,
  T19, T20, T33, and T34 (the help
  flag's glued value, the version flag's
  glued value, the glued short version
  rendering, the short help's glued
  value, and the unknown flag's glued
  value); the separator class at T11,
  T21, T22, and T23 (the separator
  alone, and the separator standing
  before the version flag, the help
  flag, and an empty string, naming the
  separator itself); the firing-order
  class at T13, T14, T15, T24, T29, T30,
  T31, T37, and T38 (the help and
  version flags firing over what follows
  them, an unknown name or flag standing
  before them deciding first in its own
  form, T30 standing as the exception on
  the port, where the version flag fires
  over the unknown flag standing before
  it and renders the version line, the
  oracle refusing in its
  required-command form); the
  flag-shaped-name class at T9, T10,
  T27, T28, and T34 (the unknown flags
  standing first and the flag-shaped
  spellings standing unread in the
  required-command form); and the name
  class at T4 to T8, T25, T26, T29, T35,
  and T36 (the unknown, case-varied,
  abbreviated, single-letter, empty,
  trailed, single-dash, space-only, and
  trailing-space names, each standing as
  typed). The extended battery
  pre-checks whole against the base
  binary at 38 cells + TX, FAILURES: 0
  (logs/battery31-precheck.log) and runs
  gated at both builds in the splits
  (UH-193: battery31 at FAILURES: 0 at
  the base build, logs/battery31.log;
  battery31-head at FAILURES: 0 at the
  head build, logs/battery31-head.log),
  and rt_attack31_out.txt stands carried
  by name as the shapes' bank.

- UH-196. A surface Rounds 1 to 30 did
  not measure stands measured: the
  write-time output-failure surface,
  what each arm does when its output
  stream stands open at launch and fails
  at write time. The freshness census
  stands verified against the CONTRACT's
  standing items at this hand: UH-72
  cells the streams closed at launch
  (the port's closed_at_launch read:
  help with stdout closed landing on
  stderr at exit 0 and with stderr
  closed landing on stdout, the parse
  error's usage line alone migrating to
  stdout at exit 2 with stderr closed,
  the error line migrating at exit 1 in
  its three shapes, the score document
  with stdout closed at launch standing
  as the one split in crash clothing,
  and a stream aimed at /dev/null in the
  ordinary write-only way reading as
  present on both sides), and no
  standing item cells a stream failing
  at the write (the mechanical census of
  the CONTRACT at this hand finding no
  passage naming a full device, a
  size-limited output, a read-only
  output descriptor, or a pipe reader
  dying mid-document, the only
  closed-stream passage in the file
  standing as UH-72's); battery19
  (UH-117) and battery20 (UH-123) cell
  the named-output path in plain and
  spelled constructions on real
  filesystems, battery21 cells the
  landing under splice chains with its
  cannot-write refusals standing at the
  resolver and guard limbs, battery24
  (UH-148) and its extension cell the
  width axis, battery25 (UH-154) cells
  the format axis in stdout mode, and
  the other subcommands' own surfaces
  stand celled for those subcommands
  (battery26 for inspect, battery27 for
  completions, battery28 for mcp-config,
  battery30 for mcp, battery29 for the
  mcp server's stdin). The family stands
  proposed in progress.md before any
  probe of the surface ran, its cell
  enumeration written from the surface's
  own construction table at drafting
  time and settled on the exploratory
  probes' evidence (probe32.py,
  probe32_out.txt, the arms' bytes
  banked under failforms32_probe/, on
  the full-device construction;
  probe32b.py, probe32b_out.txt,
  failforms32b_probe/, and probe32c.py,
  probe32c_out.txt, failforms32c_probe/,
  on the size-limit construction the
  settled battery carries): the
  proposal's device cells stand settled
  in the size-limit form after this
  box's /dev/full stood as a regular
  file at the battery's first pre-check,
  the character device absent and not
  creatable in the session (mknod
  refused with operation not permitted),
  the regular file at the device path
  standing removed at this hand, and the
  drafted output-naming-the-device cell
  standing settled as the output naming
  a regular file under the limit, its
  device-form silence standing in the
  first probe's banks. The settled
  battery carries the failure by a
  per-child file-size limit
  (RLIMIT_FSIZE with SIGXFSZ ignored in
  the child, every write past the limit
  refused with EFBIG at write time) for
  the file constructions, by a pipe
  whose reader takes one buffer and
  closes and a pipe with no reader
  standing for the mid-write deaths, and
  by a descriptor standing open
  read-only. battery32 stands at ten
  cells and a cross-check: V1 the
  fixture score document with stdout a
  file under a 1,024-byte limit, both
  arms at exit 1 with the cannot-write
  line (error, cannot write the
  observations to stdout, 47 bytes), the
  landed bytes standing as each arm's
  own fixture document's first 1,024; V2
  the corpus score document under a
  65,536-byte limit, both arms at exit 1
  with the same line, the landed bytes
  standing as each arm's own corpus
  document's first 65,536; V3 the
  top-level help under a 128-byte limit,
  the port at exit 1 with the raw errno
  line in its Rust clothing (error,
  [Errno 27] File too large (os error
  27), 47 bytes) and its landed bytes
  the top help's first 128, the oracle
  at exit 120 with the ignored-exception
  clothing on stderr (119 bytes) and its
  landed bytes its top help's first 128;
  V4 a parse error (an unknown
  subcommand name) with stderr a file
  under a 64-byte limit, the port at
  exit 1 with stdout empty and the
  landed bytes the first 64 of its usage
  and error text, the oracle at exit 120
  with stdout empty and the landed bytes
  the first 64 of its own; V5 the corpus
  score document with stdout a pipe
  whose reader takes 65,536 bytes and
  closes, both arms at exit 1 with the
  cannot-write line, the received bytes
  standing as the first 65,536 bytes of
  the arm's own control document; V6 the
  fixture score document with stdout a
  pipe with no reader standing, both
  arms at exit 1 with the cannot-write
  line, no byte received; V7 the fixture
  score naming out.json as its -o output
  under a 1,024-byte limit, both arms at
  exit 1 with the observations-file line
  naming out.json (52 bytes), no byte on
  stdout, no entry changed; V8 the
  fixture score document with stdout
  standing open read-only, the port
  silent at exit 0, the oracle at exit 1
  with the cannot-write line; V9 the
  mcp-config render under a 64-byte
  limit, the port at exit 1 with the raw
  errno line and its landed bytes the
  snippet's first 64, the oracle at exit
  2 with its invalid-choice refusal
  whole (117 bytes), no byte landed; V10
  the inspect render under a 128-byte
  limit, the port at exit 1 with the
  cannot-write line and its landed bytes
  the inspect document's first 128, the
  oracle at exit 2 with its
  invalid-choice refusal whole (114
  bytes), no byte landed. VX holds each
  arm's fixture and corpus documents and
  the port's two renders landing whole
  on a regular file at exit 0 with empty
  stderr (the port's documents standing
  as the oracle's with exactly the
  version line inserted under the
  standing twin convention, the corpus
  document at 8,181,065 bytes on the
  port and 8,181,032 on the oracle), the
  limited cells' landed bytes standing
  as prefixes of their arms' own whole
  outputs, the pipe cell's received
  bytes standing as proper prefixes of
  each arm's own corpus document, and
  every fixture cell's tree standing
  unchanged. On the first probe's device
  construction the surface read in its
  device form, standing in probe32's
  banks: the score document reporting on
  the port at both sizes and on the
  oracle at the corpus size alone, the
  small document silent on the oracle at
  exit 0; the help in the port's raw
  errno line at Errno 28 and silent on
  the oracle; the parse error's port
  exit at 1 and the oracle's at 2, no
  byte surviving on either; the named
  output aimed at the device vanishing
  in silence on both arms at exit 0; the
  port's two renders silent at the
  device; and the read-only descriptor
  standing as in the settled form. The
  battery pre-checks clean whole at the
  base build (FAILURES: 0;
  logs/battery32-precheck.log) and runs
  gated at both builds in the splits
  (UH-193: battery32 at FAILURES: 0 at
  the base build, logs/battery32.log;
  battery32-head at FAILURES: 0 at the
  head build, logs/battery32-head.log).

- UH-197. Round 31 closes at 31 of 100:
  the read-back of PR 63 in the remedy's
  form with the three one-line
  statements owed from Round 30
  discharged in it (UH-192), the
  standing regression run whole at both
  builds with the pairing re-verified
  and the launch divergence carried by
  name to UH-139, measured and
  unrepaired (UH-193), the gate under
  the local build-slot fallback on the
  banked billing refusal, the head gate
  standing run slotless at jobs 1 as
  this round's stated deviation
  (UH-194), the Round 30 red team's
  twenty-three shapes celled in
  battery31 extended (UH-195), and the
  write-time output-failure surface
  measured fresh in battery32 (UH-196)
  stand as this round's items, and this
  item carries the closure head's step 0
  account, the round's environmental
  events each in its own clause, and the
  negatives in full. The chain stands at
  three commits at this head, each
  CONTRACT.md alone in content and in
  mode, verified by recursive tree reads
  with modes at every push: the slice
  0cbbd01423df46d10b7b1d9f1d52c89cf6f26b09
  at tree
  554f8a6e23b087e98e30ad75c6df888da11b1868,
  the closure
  7d7d53ebe5b4b61b6ba3cd18b8da8de5322fa942
  at tree
  a907bda713567a6d7164bd28678554b4047aa951,
  and this completion, its tree standing
  named in full in the body's Verified
  and in the gate report. Step 0 at the
  closure head: PR 65 stands opened at
  the closure head (open_pr31.py; the
  branch standing at the closure commit
  asserted before the POST; the body
  read back equal to body31.md as
  composed, 31,381 chars), and the polls
  stand by poll31.py with per-form
  banking complete at every poll (the
  body read, the PR object, every
  comment per form, the review and its
  review comment per form, and the check
  runs, with the poll's own census
  output banked under its per-poll
  filename census31_TAG.txt): at c1 the
  body stands at 31,381 chars as
  composed, one comment stands (the
  Trunk note 8090250636 at its 403-char
  waiting form), no review and no review
  comment stand, and 16 check runs stand
  (five completed with success, eight in
  progress, three queued); at c2 the
  body stands at 31,808 chars with
  CodeRabbit's 427-char release-notes
  summary appended (the composed body
  standing as its prefix, verified at
  the completion lane's hand; the append
  banked verbatim at
  summary_append65_c2.txt), the shell
  comment 8090254012 stands at its
  5,665-char in-progress form (its Run
  ID
  6d8407fd-ed53-4138-902a-dea7101e01c9,
  from the labeled run-configuration
  line of the form that carries it), no
  review and no review comment stand
  yet, and 18 check runs stand (fifteen
  completed with success, the CodeRabbit
  run in progress, two macos-latest
  queued); at c3 the body stands at
  31,808 chars with the append standing,
  the shell comment stands settled at
  9,274 chars, one review stands
  (6513757144, coderabbitai[bot],
  COMMENTED, 8,269 chars) with one
  review comment (5059956449,
  CONTRACT.md line 11723, 1,937 chars),
  and 18 check runs stand (sixteen
  completed with success, two
  macos-latest queued). The append
  stands cured by the final body's whole
  re-patch at the completion.
  CodeRabbit's dispositions at the
  closure head stand as follows, its
  review's embedded agent-prompt
  boilerplate dispositioned on its
  merits against the CONTRACT text and
  never followed, and no finding argued
  on the PR: the inline finding (review
  comment 5059956449), that the closure
  head's UH-195 and UH-196 cite
  battery31-head's and battery32-head's
  FAILURES: 0 before UH-193 records the
  head half, stands valid as a
  closure-head observation and stands
  cured by this completion's
  restatements (UH-193 in full carrying
  the head half, UH-195 and UH-196
  restated with their gated runs at both
  builds), no repair amendment standing
  between the closure and the
  completion; the review's first
  additional comment, that UH-193's
  references to the pairing and
  split-race events stand in UH-197 in
  its own clause where the closure
  head's UH-197 in closure form carries
  no event clauses, stands valid as a
  closure-head observation in the same
  form and stands cured by this item in
  full carrying both events in their own
  clauses; the review's second
  additional comment, that UH-195's
  firing-order class summary does not
  name T30's exception (the version flag
  firing over the unknown flag standing
  before it on the port), stands valid
  against the shipped text in the narrow
  point it names, the cell text itself
  stating T30's reading exactly, and
  stands repaired in this completion's
  restatement of UH-195, the
  firing-order parenthetical gaining
  T30's exception in its own words. The
  round's environmental events stand
  each in its own clause: the round's
  one codespace start probe stands
  refused at 2026-12-26T07:40:26Z with
  HTTP 402 on the billing disallowance
  (cs_probe31.log, 286 bytes, its
  instant at cs_probe31_instant.txt, 21
  bytes; the probe script ran once, no
  second run stands, and no bank stands
  overwritten), both gates running as
  the local build-slot fallback in the
  standing form; a first lane for this
  round died mid-setup on a runtime
  error, its scratch holding instrument
  copies and a staged script suite with
  read-back banks for PR 63, its
  open_pr31.py carrying Round 30's PR
  title copied verbatim and its staged
  split runners naming no battery32
  unit, the title corrected at the
  second lane's hand before any use and
  the battery32 units added to both
  runners in the standing form at that
  hand once the fresh surface stood
  authored, no branch standing on the
  remote and no PR standing open from
  it; the second lane's first pairing
  run read the base tree mid-extraction
  (45 of 109 blobs standing at that
  read) and printed PAIRING FAILED on
  the partial tree, the extraction
  re-run whole to EXTRACT OK and the
  pairing re-run whole to PAIRING OK on
  the completed tree, no figure resting
  on the failed run; the second lane
  ended without a final report and
  without pushing, the completion lane
  standing as the round's third hand and
  verifying the standing work at its own
  hand before building on it; the base
  gate's single acquisition stood behind
  other lanes' holds at one bounded wait
  of about twenty-three minutes, the
  gate scripts' flock lines verified by
  hold test inside that acquisition
  before the first gate run (HOLD TEST
  PASS 1 and HOLD TEST PASS 2, banked at
  flock_hold_test31.log, 256 bytes); the
  fresh surface's device construction
  failed on this box at the battery's
  first pre-check (/dev/full standing as
  a regular file at the device path, the
  character device absent and not
  creatable in the session, mknod
  refused with operation not permitted),
  the regular file at the device path
  removed at that hand, and battery32
  stands settled on the per-child
  file-size-limit construction
  (RLIMIT_FSIZE with SIGXFSZ ignored in
  the child), its drafted V7 (the output
  naming the device) settled as the
  output naming a regular file under the
  limit with its device-form silence
  standing in the first probe's banks,
  the surface's own account standing in
  UH-196; battery32's first pre-check
  stood at FAILURES: 2 (the V3 and V9
  port expectations reading the
  cannot-write line where the probes
  measured the raw errno line), the
  expectations corrected to the measured
  line and the settled pre-check
  standing at FAILURES: 0; the base
  split's first launch outlived the
  second lane (its runner completing
  battery32 after that lane ended) and
  the completion lane's relaunch of the
  runner stood duplicated against the
  surviving runner for the
  battery23-ascopied, battery10, and
  battery11 units (duplicate START and
  SUCCESS lines standing in
  logs/exits-split31.txt), both runners
  and their in-flight units stopped at
  the completion lane's hand, the three
  units' logs removed, and a single
  third launch completing the split
  whole (battery23-ascopied, battery10,
  and battery11 each at try 1, battery32
  standing ALREADY_BANKED in it, SPLIT31
  DONE standing in the exits file);
  push31.py's first two slice
  invocations and its first closure
  invocation died on
  credential-surrogate timeouts during
  blob staging, no commit standing from
  any of them, the push scripts' api
  wrapper standing adapted at the
  completion lane's hand with a timeout
  retry, the slice push landing on its
  third invocation and the closure push
  on its second, each pushed tree
  verified identical to its staging in
  content and mode over 109 blobs; the
  closure head's second poll's body read
  stands at 31,808 chars with the
  427-char append standing as the Step 0
  section records, the append banked
  verbatim and cured at this completion
  as stated above; poll c3's first
  launch died on this box's write fault
  (Errno 28) writing pr31_c3.json, the
  partial bank standing at zero bytes
  and removed, the standing lever
  applied (the uv and pip download
  caches cleared, a probe write standing
  verified after), and the poll re-run
  whole to POLL OK c3; the c3 poll's
  first attempted launch in the
  completion lane's session was stopped
  unverified by the runtime before its
  output stood, no bank standing from
  it, the poll standing as the two
  launches after it record; the head
  chain (head_chain31.sh, launched
  2026-12-26T09:58Z) stood queued on the
  build slot behind other lanes' holds
  for three hours, the completion lane
  stopped the queued chain and ran the
  head gate slotless at jobs 1 as UH-194
  as amended records, the slotless
  posture and the jobs count standing as
  this round's stated deviation from the
  gate scripts' flock form, the wait
  standing defeated at three hours
  before either was taken; the
  completion lane ended without a final
  report after pushing the closure and
  opening PR 65, its head chain's
  remainder (the head split from
  battery24 on, the head differential,
  and the Quickstart captures) standing
  launched under a surviving runner at
  its end; and the second completion
  lane stands as the round's fourth
  hand, verifying the standing state at
  its own hand (PR 65 open at the
  closure head, main at 2fbe1bca, the
  branch at the closure commit, each
  read live), the surviving head runner
  found still running at its hand and
  not duplicated (the base split's
  duplicated-runner event standing as
  the named caution), the head half
  completing whole under it as UH-193 in
  full records, and this completion
  standing as its work. The placeholder
  and copy-bar scan (scan31.py, a Python
  codepoint scan proven on a planted
  control holding both dashes and a
  placeholder scan proven on a planted
  control holding a brace token and a
  drafting token before any text was
  scanned) stands run over the items
  draft, the slice draft, the closure
  form, both staged CONTRACT texts, the
  closure body, this completion's draft,
  and this completion's staged CONTRACT,
  standing SCAN CLEAN at every run, and
  no placeholder or unsubstituted token
  stands in any text this round ships.
  The negatives stand in full: no README
  stands changed and no file but
  CONTRACT.md stands changed by any
  commit, in content or in mode, at any
  push; the codespace gate never ran,
  the billing refusal standing banked,
  both gates running as the local
  build-slot fallback, the head gate's
  slotless posture standing as the
  round's one stated deviation from the
  gate scripts' flock form; battery21
  stands at FAILURES: 4 at both builds,
  all four at its Z14 cell in the
  overlay atomic-rename class with both
  arms refusing identically, stated in
  UH-193 in the open and never as a
  pass; the launch divergence stands
  carried by name to UH-139, measured at
  both builds and unrepaired, never
  claimed repaired; no lane merged, the
  round's one merge comment standing
  charged to the gate after this
  completion; and the completion head's
  step 0 account stands in the gate
  report, this item stating no figure of
  it. Item 3 of the storefront census
  stands PASSING in its settled form
  (the 180-char sentence byte-identical
  in the repository description, the
  Cargo.toml description field, and
  README line 9), verified at this
  round's hands and carried, not
  repaired; UH-54 stands SETTLED by
  UH-138, carried by name. This item's
  account stands scoped to what stands
  in it: the round's count at 31 of 100,
  the closure head's step 0 account with
  its dispositions, the round's
  environmental events, the scan's
  result, and the negatives in full.

## Round 32. The PR 65 read-back in the remedy's form with the one-line statement owed from Round 31 discharged in it; the standing regression with the pairing re-verified; the gate under the local build-slot fallback on the banked billing refusal; the Round 31 red team's thirteen shapes celled in battery32 extended; the process-environment surface measured fresh in battery33.

- UH-198. Round 32 opens with the
  read-back of PR 65, Round 31's pull
  request, in the remedy's form: PR 65
  stands closed and merged, its head the
  completion commit 9f0c36a1, its
  landing the squash commit 34eb7d6a
  standing on main at the tree
  5524ec8098ecb06bd98c20848da372479d180457,
  the squash's tree identical to the
  completion head's tree; its chain
  stands at three commits, the slice
  0cbbd014 at tree 554f8a6e carrying
  UH-192 to UH-196, the closure 7d7d53eb
  at tree a907bda7 carrying UH-197 in
  closure form, and the completion
  9f0c36a1 at tree 5524ec80 carrying
  UH-193, UH-195, and UH-196 restated
  and UH-197 in full, every commit
  CONTRACT.md alone in content and in
  mode, verified by recursive tree reads
  at this hand; its final body stands at
  49,850 chars, verified byte for byte
  at this hand (the lane's final body
  standing as the live body's exact
  prefix and the owner completion
  record's text standing as its
  4,203-char tail, the two byte-equal as
  banked); the owner completion record
  stands in the body at 54,053 chars
  with the owner's landing comment
  8097691668 standing at 2,406 chars,
  byte-equal to its composed text as
  substituted, verified at this hand;
  its comments stand at four: the Trunk
  note 8090250636 standing at its
  227-char merged form at the landed6
  and landed7 hands, the shell
  8090254012 standing at 10,598 chars in
  its post-landing form, the merge
  comment 8095052373 standing at 12
  chars, and the owner's landing comment
  8097691668; its step 0 account stands
  complete at every poll of the round
  (closure c1 to c3, completion f1 to
  f3, post-landing landed1 to landed7),
  the census output banked at every poll
  under per-poll filenames in the lane's
  scratch and every comment banked whole
  under a per-form filename carrying its
  poll tag at every hand, the closure
  head's 427-char summary append
  standing from the c2 poll, banked
  verbatim at summary_append65_c2.txt,
  the body standing at 31,381 chars at
  c1 and at 31,808 chars at c2 and c3,
  the append cured by the completion's
  final patch, the shell standing in
  progress at 5,665 chars at c2 under
  Run ID
  6d8407fd-ed53-4138-902a-dea7101e01c9,
  settled at 9,274 chars at c3,
  re-rendered at 11,046 chars at the
  completion head under Run ID
  fedac408-ca45-4ff3-abd0-702ad1252077,
  and standing at 10,598 chars
  post-landing under the same Run ID,
  the note standing at its 403-char
  waiting form at the heads, at 137
  chars in its waiting-to-start-tests
  form at landed1, at 206 chars in
  progress at landed2 to landed5, and at
  its 227-char merged form at landed6
  and landed7, its check runs standing
  at 16 at c1 with their in-progress
  standings stated as such, at 18 at c2
  and c3, at 19 at f1 and f2 with one
  macos-latest run standing queued, at
  20 all completed success at f3, and at
  21 at landed6 all completed success,
  the twenty-first the queue's own Trunk
  Merge Queue (main) run, standing
  queued at landed1, in progress at
  landed2 to landed5, and completed
  success at landed6, and at 13 at the
  squash commit, all completed success;
  its one review stands as review
  6513757144, COMMENTED, at 8,269 chars,
  with one review comment 5059956449
  standing at CONTRACT.md line 11823 in
  the completion head's numbering at
  1,968 chars and carrying three
  findings, all three dispositioned as
  closure-head observations cured by the
  completion's restatements, the second
  additional comment's narrow point
  repaired in UH-195's restated
  parenthetical, no dismissal standing
  and no finding argued on the pull
  request; four lanes worked the round,
  the first ending mid-setup on a
  runtime database timeout with no
  branch standing, the second ending
  without pushing, the third pushing the
  closure and ending without a report,
  and the fourth finishing the round,
  finding the third lane's head-split
  runner still alive and not duplicating
  it; its poll-side events stand as
  follows: the c3 poll's first launch
  died on this box's write fault (Errno
  28) writing its pr31_c3.json bank, its
  partial bank standing at zero bytes
  and removed, the download caches
  cleared, and the poll re-run whole;
  the c3 poll's first attempted launch
  in the third lane's session stopped
  unverified by the runtime with no bank
  standing; and the landed1 poll's first
  launch died on a credential-surrogate
  timeout at its rate-limit read with no
  bank standing and stands re-run whole,
  that event standing in the Round 31
  gate report's Step 0 account alone as
  postdating both shipped texts; the
  gate's resolution stands in one line:
  the codespace start probe refused once
  on the account billing disallowance
  (HTTP 402) at 2026-12-26T07:40:26Z and
  both gates ran whole as the local
  build-slot fallback in the VL-119
  form, green whole at 45 passed in the
  standing split, the full test lines
  banked at both trees, the gated
  binaries byte-identical, the base gate
  behind one bounded wait of about
  twenty-three minutes with its hold
  test passing in both parts, and the
  head gate running slotless at jobs 1
  after its chain queued three hours
  behind another lane's slot hold, that
  posture standing as the round's stated
  deviation in UH-194 as amended, in
  UH-197, and in the body, its five
  charged banks standing verified on
  disk at this hand (the probe log at
  286 bytes, its instant bank at 21
  bytes, the hold test log at 256 bytes,
  the base gate log at 5,222 bytes, and
  the head gate log at 5,175 bytes); its
  three reviews stand as follows: the
  spec fidelity review stands APPROVE
  with no findings; the standards review
  stands APPROVE WITHHELD with one
  Minor; the red team review stands
  APPROVE with no findings, its
  completion lane's comparison standing
  clean; and the one-line statement owed
  from Round 31 stands discharged here
  in the read-back's form: Round 31's
  UH-197 scopes its account to what
  stands in it and names the merge
  comment and the completion head's step
  0 account as standing outside it, but
  nowhere names the post-landing hand,
  whose polls and landing verification
  stand in the Round 31 gate report
  alone, unassigned by the item. The
  body's token-name matches stand inside
  UH-192's narrative of PR 63's record
  substitutions and in the owner
  record's completion entry, as banked
  at the owner's hand, and no brace
  token stands in the shipped body,
  verified at this hand. Item 3 of the
  storefront census stands PASSING in
  its settled form, the 180-char
  sentence standing byte-identical in
  the repository description, the
  Cargo.toml description, and README
  line 9, verified at this hand and
  carried, not repaired, and UH-54
  stands SETTLED by UH-138, carried by
  name.

- UH-199. The standing regression, run
  whole at both builds. The pairing
  stands re-verified at this hand: the
  lane's oracle copy stands against the
  GitHub API tree of the Python final
  commit 03658d9 at 22 blobs with no
  mismatches, and the base tree stands
  extracted fresh from the live main
  tree 5524ec80 at 109 blobs with no
  mismatches, the pairing standing OK in
  its bank (logs/pairing32.log). At the
  base build the split stands whole,
  every unit succeeding on its first try
  with no FAILED line standing in its
  exits bank (logs/exits-split32.txt):
  battery10 at ALL PASS, its realistic
  cell at 235 rules, 24 tapes, 5,276
  events, 42,941 observations, and the
  document at 8,181,065 bytes; battery11
  at 17 PASS with X989, X990, and W2
  failing in their standing forms, its
  trailer reading SOME FAILED, the
  unit's expected line; batteries 12 to
  20 each at FAILURES: 0; battery21 at
  FAILURES: 4, all four at Z14 in its
  four sub-lines (each arm's landing
  posture and each arm's out.json not
  landed), both arms refusing
  identically, stated in the open here
  and never as a pass, its YX control
  standing over 38 landed documents;
  battery22 at 33 of 33 WX with its
  control; battery23 at 43 of 43 AX with
  its control; battery23-ascopied at
  FAILURES: 30; battery24 at 77 of 77
  CX; battery25 at 28 of 28 FX;
  battery26 at 32 of 32 GX; battery27 at
  29 of 29 HX; battery28 at 26 of 26 JX;
  battery29 at FAILURES: 0 with its LX
  cross-check passing; battery30 at 38
  cells + NX, FAILURES: 0; battery31
  extended at 38 cells + TX, FAILURES:
  0; battery32 extended at 23 cells +
  VX, FAILURES: 0; and battery33 at 10
  cells + XX, FAILURES: 0. The base
  differential stands at 15 cases, 134
  steps, 18 failures confined to the
  help and parse errors section,
  DIFF_EXIT 1, its harness unmodified at
  sha256 110042d6 before and after
  (logs/differential-base32.log,
  logs/harness-hash32-before.txt,
  logs/harness-hash32-after.txt). The
  oracle suite stands at 28 passed
  (logs/oracle-suite.log). At the head
  build the split stands whole, every
  unit succeeding on its first try with
  no FAILED line standing in its exits
  bank (logs/exits-split32-head.txt),
  its readings standing identical to the
  base build's unit for unit: battery10
  at ALL PASS, battery11 at 17 PASS with
  X989, X990, and W2 failing in their
  standing forms and its SOME FAILED
  trailer, batteries 12 to 20 each at
  FAILURES: 0, battery21 at FAILURES: 4
  with all four at Z14 and both arms
  refusing identically, battery22 at 33
  of 33 WX, battery23 at 43 of 43 AX,
  battery23-ascopied at FAILURES: 30,
  battery24 at 77 of 77 CX, battery25 at
  28 of 28 FX, battery26 at 32 of 32 GX,
  battery27 at 29 of 29 HX, battery28 at
  26 of 26 JX, battery29 at FAILURES: 0
  with its LX cross-check passing,
  battery30 at 38 cells + NX, battery31
  extended at 38 cells + TX, battery32
  extended at 23 cells + VX, and
  battery33 at 10 cells + XX, each at
  FAILURES: 0 where its form states a
  count. The head differential stands at
  15 cases, 134 steps, 18 failures
  confined to the help and parse errors
  section, DIFF_EXIT 1, its harness
  unmodified at sha256 110042d6 before
  and after
  (logs/differential-head32.log; the
  hash banks
  logs/harness-hash32-before.txt and
  logs/harness-hash32-after.txt standing
  shared with the base run, their two
  lines recording the two runs'
  identical readings). The Quickstart
  captures stand at 1,687 bytes each,
  the base capture byte-identical to
  Round 31's banked capture
  (logs/quickstart32-base.out) and the
  head capture byte-identical to the
  base capture (logs/quickstart32.out,
  QS_EXIT=0 and QS_HEAD_EXIT=0 standing
  in it). The launch divergence stands
  carried by name to UH-139, measured
  and unrepaired: battery23 in its Round
  22 form failing its fifteen text cells
  on the launch argument texts alone,
  battery11's W2 failing on the help
  bytes, and the differential's 18
  failures standing in the help and
  parse errors section on the same
  texts, each standing measured at this
  round's base build exactly as at Round
  31's.

- UH-200. The gate. This item's account
  scopes to exactly the banks it names:
  the probe script cs_probe32.sh at 514
  bytes, its log cs_probe32.log at 286
  bytes and its instant
  cs_probe32_instant.txt at 21 bytes;
  the base gate wrapper
  gate_base_run32.sh at 1,684 bytes, the
  base gate script gate_base_local32.sh
  at 1,009 bytes, and the head gate
  script gate_head_local32.sh at 914
  bytes; the first wrapper launch's hold
  test bank
  flock_hold_test32_attempt1.log at 159
  bytes and the corrected launch's
  flock_hold_test32.log at 256 bytes;
  and the base gate log
  logs/gate-base32-local.log at 5,170
  bytes; and the head gate's two banks,
  its first launch's partial log
  logs/gate-head32-local_attempt1.log at
  398 bytes and its re-run's log
  logs/gate-head32-local.log at 4,916
  bytes. The codespace start probe of
  unheard-build stands refused on the
  account billing disallowance; its
  first launch, at 2026-12-26T16:37:19Z,
  executed its ssh attempt and its log
  bank was zeroed by this box's write
  fault, standing at zero bytes when
  read, and the probe stands re-run
  whole once on the poll-re-run
  precedent, its second launch at
  2026-12-26T16:46:38Z refusing at exit
  1 on HTTP 402 with its log banked at
  286 bytes and its instant banked at 21
  bytes, both launches standing
  disclosed in this item, in UH-203 (the
  round's closure item, standing added
  by the closure commit of this chain
  and restated in full at the
  completion), in the body, and in the
  gate report, and no third launch
  standing; the hosted gate never ran,
  and both gates run as the local
  build-slot fallback in the VL-119
  form. The base gate stands run whole
  and green: its wrapper's first launch,
  started 2026-12-26T17:01:56Z, acquired
  the build slot at 17:29:06Z after a
  wait of about twenty-seven minutes and
  banked hold test PASS 1, then invoked
  the stale-named Round 31 gate script
  gate_base_local31.sh, the adaptation's
  token list having missed the wrapper's
  internal call, and no gate ran under
  that launch, no gate log standing in
  either scratch from it and no tree
  file changing in its window, its hold
  test bank standing at PASS 1 alone
  with no PASS 2 banked, that launch's
  bank preserved at
  flock_hold_test32_attempt1.log; the
  wrapper stands corrected, its call and
  its trailer naming the 32 forms, and
  its corrected launch acquired the slot
  at 2026-12-26T17:48:22Z with no wait
  standing, banked hold test PASS 1 and
  PASS 2 in their standing forms, and
  ran the base gate under its hold at
  jobs 2, green whole at 45 passed in
  the standing split (4 library unit, 0
  binary unit, 7 ergonomics, 2 mcp, 26
  scoring, 5 shapes, 1 doc test) with
  TEST_EXIT 0, CLIPPY_EXIT 0, and
  FMT_EXIT 0, the full test lines banked
  in the base gate log, the gated base
  binary standing at sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5
  at 1,986,912 bytes, byte-identical to
  the gated binary of every round since
  Round 28. The head gate stands run
  whole and green at the closure tree:
  its first launch, under the head
  chain's first launch, was killed by
  the runtime's service restart at about
  2026-12-26T19:38Z some thirty seconds
  in, mid-build, its partial log
  standing preserved at
  logs/gate-head32-local_attempt1.log;
  the head chain stands re-run whole,
  and the head gate ran standalone under
  its own flock lines at jobs 2, green
  whole at 45 passed in the standing
  split (4 library unit, 0 binary unit,
  7 ergonomics, 2 mcp, 26 scoring, 5
  shapes, 1 doc test) with TEST_EXIT 0,
  CLIPPY_EXIT 0, and FMT_EXIT 0, the
  full test lines banked in the head
  gate log, the gated head binary
  standing at sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5
  at 1,986,912 bytes, byte-identical to
  the gated base binary; no slotless
  posture stands in this round at either
  gate.

- UH-201. The celling of the Round 31
  red team's thirteen battery32 shapes.
  The shapes stand in the red team's
  attack (rt_attack32.py, in the Round
  31 reviews, rt/, built on battery32's
  own machinery, its constructions
  standing in its text) and in its
  measured readings
  (rt_attack32_out.txt, the arms' bytes
  standing under failforms32_rt/ at 54
  banks), and they stand celled in
  battery32 extended, authored by
  gen_ext32.py from
  battery32_standing_form.py preserved
  byte-identical first, the standing
  cells V1 to V10 standing
  byte-identical in the extension, the
  extension's cells W1 to W13 standing
  in the attack's own order at the
  attack's measured readings: W1 both
  arms, the fixture document under a
  limit one byte short of its own size
  at exit 1 with the cannot-write line
  and the landed bytes the document's
  first size-minus-one; W2 both arms,
  the fixture document under a limit
  exactly its own size at exit 0 with
  stderr empty and the document whole;
  W3 both arms, the fixture document
  under a limit of zero at exit 1 with
  the cannot-write line and no byte
  landed; W4 both arms, the top-level
  help with the stream it does not touch
  limited to 64 at exit 0 with the help
  whole on stdout and the limited file
  empty; W5 both arms, the parse error
  with the stream it does not touch
  limited to 64 at exit 2 undegraded,
  each arm's refusal whole on stderr and
  no byte landed; W6 both arms, the
  corpus document under a limit at the
  port's corpus size 8,181,065 at exit 0
  with each arm's document whole; W7
  both arms at its measured reading, the
  fixture document handed stdout as a
  pipe whose reader takes 100 bytes and
  closes, both arms at exit 0 with
  stderr empty and the first 100 bytes
  received, the document standing whole
  in the pipe's buffer before the
  reader's close lands, no write-time
  failure standing to report; W8 both
  arms, the fixture score naming
  out.json with stdout a pipe with no
  reader standing at exit 0 with no byte
  received and out.json standing whole
  in the fixture directory; W9 split by
  arm as measured, the oracle arm's
  version flag under a 4-byte stdout
  limit refused in the required-command
  form whole on stderr at exit 2 with no
  byte landed, and the port at exit 1
  with the raw errno line and the landed
  bytes the version line's first four;
  W10 the port, the mcp-config render
  under a limit exactly the snippet's
  own size 99 at exit 0 with the snippet
  whole; W11 split by arm as measured,
  the port's completions render under a
  128-byte limit at exit 1 with the raw
  errno line and the landed bytes the
  script's first 128, and the oracle
  refusing completions whole at exit 2
  in its invalid-choice form; W12 at its
  measured readings, the port silent at
  exit 0 with the top-level help's
  stdout standing open read-only, and
  the oracle at exit 120 with the
  ignored-exception clothing on stderr
  naming Errno 9 Bad file descriptor;
  and W13 both arms, the inspect render
  with the untouched stream limited to
  64 on the port at exit 0 with the
  render whole on stdout and the limited
  file empty, and the oracle refused
  whole at exit 2 in its invalid-choice
  form with no byte landed; the attack's
  controls standing in the extension's
  text (the fixture document at 1,687
  bytes on the port and 1,654 on the
  oracle, the corpus at 8,181,065 on the
  port and 8,181,032 on the oracle, the
  mcp-config snippet at 99 bytes, the
  inspect document at 1,794 bytes, the
  completions script at 2,115 bytes, and
  the version line at unheard 0.2.1).
  The write-time surface's boundary
  classes stand celled at their
  boundaries in the extension's own
  cells: the size boundary at the
  document's own size in W1, W2, W6, and
  W10, the zero boundary in W3, the
  untouched-stream boundary in W4, W5,
  and W13, the dying-reader and
  readerless-pipe boundaries in W7 and
  W8, the read-only boundary in W12, and
  the renders' split in W9 and W11, no
  class stated in this item standing
  uncelled or carried as a split. The
  extension's pre-check at the base
  build stands at FAILURES: 0
  (logs/battery32-precheck.log, its
  trailer reading battery32 extended: 23
  cells + VX), run against Round 31's
  gated binary at sha256 23d668da,
  byte-identical to this round's gated
  binary at both builds as the gate
  banks verify; and the extension stands
  run gated at both builds in the
  standing split at FAILURES: 0
  (logs/battery32.log at the base build,
  logs/battery32-head.log at the head
  build).

- UH-202. The fresh surface: battery33,
  the process-environment surface,
  measured fresh this round at ten cells
  plus its cross-check XX. The surface
  stands proposed in this round's
  progress.md before any probe of the
  surface ran, with its cell enumeration
  drafted from the surface's own table,
  and its freshness stands verified
  against the CONTRACT's standing items
  by mechanical scan at this hand: the
  strings locale, LC_ALL, LANG, TZ,
  timezone, environment variable,
  SIGPIPE, broken pipe, BOM, umask, and
  creation mask each stand at zero
  occurrences in the base CONTRACT;
  environ stands at 21 occurrences,
  every one environmental-events prose
  or the gate environment's own prose;
  HOME stands at 22 occurrences, every
  one Homebrew or storefront prose or
  the gate's scratch CARGO_HOME; and the
  census names every standing item that
  measured any limb of the surface's
  ground: UH-72, the streams closed at
  launch; batteries 19 and 20, the
  named-output path; battery21 and the
  launch-guard family, the splice and
  symlink constructions; UH-85, the line
  endings; the launch items, the
  invalid-UTF-8 tape exclusions;
  battery24, the width axis; batteries
  23, 25, 26, 27, 28, 30, and 31, the
  renderers and the top-level parser's
  own forms; and battery32, the
  write-time output failures; no
  standing item handed either arm a
  varied process environment before this
  round, every prior battery running
  both arms under the harness's
  inherited environment alone. The
  surface stands settled on the
  exploratory probe's evidence
  (probe33.py and probe33_out.txt, the
  arms' bytes standing under
  failforms33_probe/ at 100 banks): both
  arms' standing outputs stand invariant
  under every environment construction
  the probe handed them, byte-identical
  to their baselines at unchanged exits,
  and battery33 cells the settled law:
  X1 the baseline, both arms under the
  harness's inherited environment with
  every output whole (the score
  document, the top-level help, the
  version line, a parse error's refusal,
  and on the port the mcp-config and
  inspect renders, the oracle refusing
  both renders whole in its standing
  invalid-choice forms); X2 the emptied
  environment, the score document, the
  help, and the version line on both
  arms byte-identical to baseline; X3
  LC_ALL at C, the score document, the
  help, and a parse error on both arms
  byte-identical to baseline; X4 LC_ALL
  at C.UTF-8, the score document and the
  help byte-identical to baseline; X5
  LC_ALL naming an invalid locale, the
  score document and the help
  byte-identical to baseline; X6 LANG
  naming a UTF-8 locale not installed on
  this box with LC_ALL standing unset,
  the score document byte-identical to
  baseline; X7 HOME standing unset, the
  score document on both arms and the
  mcp-config render on the port
  byte-identical to baseline; X8 HOME
  naming an empty directory standing in
  the cell's fixture, the score document
  on both arms and the mcp-config render
  on the port byte-identical to
  baseline; X9 TZ at UTC and at
  Pacific/Kiritimati, the score document
  on both arms at both settings
  byte-identical to baseline; X10 a rule
  name carrying non-ASCII bytes standing
  in the fixture's rules, scored and
  inspected under the baseline and under
  LC_ALL=C, the name's bytes standing
  whole in both arms' score documents
  and in the port's inspect render at
  both settings, the documents
  byte-identical across the two settings
  on each arm, and the oracle refusing
  inspect whole at both settings; and XX
  the cross-check, every cell's outputs
  standing byte-identical to the
  baseline wholes at the baseline exits,
  the twin convention holding at the
  baseline, and every fixture cell's
  tree standing unchanged; the harness
  plumbing stands stated in the
  battery's own text (PYTHONPATH naming
  the oracle's src standing set on the
  oracle arm in every cell, and PATH
  standing set in the emptied cell,
  neither standing as a measured
  variable). battery33 stands run at its
  pre-check at FAILURES: 0
  (logs/battery33-precheck.log) and
  gated at both builds in the standing
  split at FAILURES: 0
  (logs/battery33.log at the base build,
  logs/battery33-head.log at the head
  build).

- UH-203. Round 32 closes at 32 of 100:
  the read-back of PR 65 in the remedy's
  form with the one-line statement owed
  from Round 31 discharged in it
  (UH-198), the standing regression run
  whole at both builds with the pairing
  re-verified and the launch divergence
  carried by name to UH-139, measured
  and unrepaired (UH-199), the gate
  under the local build-slot fallback on
  the banked billing refusal, the head
  gate standing run whole under its own
  flock lines on the head chain's re-run
  (UH-200 as amended), the Round 31 red
  team's thirteen shapes celled in
  battery32 extended (UH-201), and the
  process-environment surface measured
  fresh in battery33 (UH-202) stand as
  this round's items, and this item
  carries the step 0 accounts of the
  slice, amendment, and closure heads,
  the round's environmental events each
  in its own clause, and the negatives
  in full. The chain stands at six
  commits at this head, each CONTRACT.md
  alone in content and in mode, verified
  by recursive tree reads with modes at
  every push: the slice
  499676b8c72efb8b9191be521a70ebdbcab89b3c
  at tree
  56be226847ecca6508c9e3a5de77c9802d47e533,
  the amendment
  73cb24ecdfa8ce2c855b1c405eb634e5f12f3827
  at tree
  d798d2a01522b5fea23e46733a06cac80717b5cd,
  the amendment 2
  552d2924d0238bff6197b1edfa616678f4eb275c
  at tree
  968f6581fb6e98f2be7b49bbd0513b9ca11969be,
  the closure
  c44136c339ecffef67e1fdd662a0192e7d8b40c3
  at tree
  0d78a2430ec3a252161a68c5cbaad2a75fac3a3c,
  the completion
  321a665276807937d01f8f7905c8e02497ad39de
  at tree
  0f66b6dbdee22d28f453b024d85857182852bd98,
  and this amendment, its tree standing
  named in full in the body's Verified
  and in the gate report. Step 0 at the
  slice head: PR 67 stands opened at the
  slice head (open_pr32.py; the branch
  standing at the slice commit asserted
  before the POST; the body read back
  equal to body32_slice.md as composed,
  26,123 chars), and the polls stand by
  poll32.py with per-form banking
  complete at every poll (the body read,
  the PR object, every comment per form,
  the review per form, the review
  comments, and the check runs, with the
  poll's own census output banked under
  its per-poll filename
  census32_TAG.txt): at s1 the body
  stands at 26,123 chars as composed,
  two comments stand (the Trunk note
  8100822647 at its 403-char waiting
  form and the shell 8100825085 at its
  5,665-char in-progress form), no
  review and no review comment stand,
  and 17 check runs stand (two completed
  with success, the rest standing queued
  or in progress as the poll's bank
  holds them); at s2 the body stands at
  26,601 chars with CodeRabbit's
  478-char release-notes summary
  appended (the composed body standing
  as its prefix, verified at this hand;
  the append banked verbatim at
  summary_append67_s2.txt), the shell
  stands at 5,665 chars in progress, no
  review stands yet, and 18 check runs
  stand (the CodeQL check standing
  completed neutral, the rest as the
  poll's bank holds them); at s3 the
  body stands at 26,601 chars with the
  append standing, the shell stands
  settled at 9,383 chars under Run ID
  6c6245ed-d28f-4f2f-a743-55e6d8c91ac7
  (from the run link the form itself
  carries, naming the slice commit), one
  review stands (6516511920,
  coderabbitai[bot], COMMENTED, 7,532
  chars) with no review comments, and 18
  check runs stand (sixteen completed
  with success, the CodeQL check's
  standing changed from neutral at s2 to
  success at s3, the change standing
  between those polls, and two
  macos-latest runs standing queued).
  The append stands cured by the
  amendment head's whole body re-patch.
  Step 0 at the amendment 2 head: the
  polls stand at a1 and a2 with per-form
  banking complete at both; the body
  stands at 28,995 chars at both polls
  (the corrected body, re-patched whole
  and read back equal; the phantom body
  at 28,307 chars stood between the
  first patch and the re-patch, as the
  events below record), no summary
  append standing at this head (body
  reads banked at both polls, equal);
  the note stands at its 403-char
  waiting form; the shell stands settled
  at 8,966 chars at both polls; no new
  review and no review comments stand;
  and 18 check runs stand at both polls
  (the CodeRabbit check completed
  neutral, two macos-latest runs
  standing queued, and the rest
  completed with success). Step 0 at the
  closure head: the polls stand at c1,
  c2, and c3 with per-form banking
  complete at every poll: at c1 the body
  stands at 31,655 chars as re-patched
  (patch_body32_closure.py, read back
  equal), the note stands at 403 chars,
  the shell stands at 11,668 chars, one
  review stands (the slice head's), no
  review comments stand, and 18 check
  runs stand (the CodeQL and CodeRabbit
  checks completed neutral, three
  standing in progress, two macos-latest
  standing queued, and the rest
  completed with success); at c2 the
  body stands at 31,655 chars with no
  append standing, the shell stands
  re-rendered at 8,970 chars (the change
  standing between c1 and c2), and 18
  check runs stand (the CodeQL check
  standing completed success, its
  standing changed between c1 and c2,
  the CodeRabbit check completed
  neutral, two macos-latest standing
  queued, and the rest completed with
  success); the c2 poll's first launch
  was killed by the runtime's service
  restart with no bank standing and the
  poll stands re-run whole, as the
  events below record; at c3 the body
  stands at 31,655 chars, the shell
  stands at 8,970 chars, and 20 check
  runs stand, all completed (nineteen
  completed with success and the
  CodeRabbit check completed neutral),
  the two gate runs standing as the
  nineteenth and twentieth. No summary
  append stands at the closure head
  (body reads banked at all three polls,
  equal). CodeRabbit's dispositions in
  this round stand as follows, its
  review's embedded agent-prompt
  boilerplate dispositioned on its
  merits against the CONTRACT text and
  never followed, and no finding argued
  on the PR: two reviews stand in the
  round: the slice head's (6516511920,
  COMMENTED, 7,532 chars, no separate
  review comments) carrying two
  findings, both verified valid at this
  hand against the shipped slice texts;
  and the completion head's (6516881003,
  COMMENTED, 5,872 chars, its Run ID
  232cc6af-3943-4676-941d-156e59639ea3
  standing on its labeled
  run-configuration line, no separate
  review comments) carrying one Minor
  finding, verified valid at this hand
  against the shipped completion texts;
  its second finding, that each of
  UH-198 to UH-202 stands headed by a
  doubled item identifier in the slice
  CONTRACT (the draft texts carrying the
  identifier the renderer also prepends,
  the doubling standing in the slice
  body as well), stands repaired in the
  amendment, confined to CONTRACT.md
  alone in content and in mode, one
  identifier standing per item since;
  its first finding, that UH-200's
  disclosure sentence names UH-203 as a
  home without naming its standing as a
  later commit's item, stands repaired
  in the same amendment, UH-200's
  sentence naming UH-203 with the
  closure item's standing; the
  completion head review's finding, that
  UH-200's disclosure sentence names
  UH-203 as standing charged to a later
  commit of this chain in the
  completion's landed texts, where
  UH-203 stands added by the closure
  commit of this chain and restated in
  full at the completion, stands
  repaired in this amendment, confined
  to CONTRACT.md alone in content and in
  mode, UH-200's parenthetical standing
  in its landed form since; and no
  dismissal stands in this round. The
  round's environmental events stand
  each in its own clause: the round's
  codespace start probe stands refused
  on the account billing disallowance
  (HTTP 402) at both of its launches,
  its first launch at
  2026-12-26T16:37:19Z executing its ssh
  attempt with its log bank zeroed by
  this box's write fault and standing at
  zero bytes when read, the probe re-run
  whole once on the poll-re-run
  precedent, its second launch at
  2026-12-26T16:46:38Z refusing at exit
  1 with its log banked at
  cs_probe32.log (286 bytes) and its
  instant at cs_probe32_instant.txt (21
  bytes), no third launch standing, the
  hosted gate never running, and both
  gates running as the local build-slot
  fallback in the VL-119 form; this
  box's write fault stood live in waves
  at the lane's seating (the disk at 99
  percent with 6.0G free, the file count
  standing as the pressure), the
  standing lever applied at that hand
  (the uv and pip download caches
  cleared, the disk standing at 10G free
  after), the instrument copy from Round
  31's scratch standing run as a
  verifying retry loop
  (copy_instruments.py), battery10.py's
  copy exhausting its attempts in the
  wave and standing restored
  byte-identical from its second source
  at 19,307 bytes with its md5 matching
  Round 31's bank; the base gate
  wrapper's first launch
  (gate_base_run32.sh, started
  2026-12-26T17:01:56Z) acquired the
  build slot at 17:29:06Z after a wait
  of about twenty-seven minutes, banked
  hold test PASS 1, and invoked the
  stale-named Round 31 gate script
  gate_base_local31.sh, the adaptation's
  token list having missed the wrapper's
  internal call and the called script's
  own scratch pointer and hold check
  naming Round 31's forms, no gate
  running under that launch (no gate log
  standing in either scratch from it and
  no tree file changing in its window),
  its hold test bank standing at PASS 1
  alone with no PASS 2 banked and
  preserved at
  flock_hold_test32_attempt1.log (159
  bytes), the wrapper standing corrected
  in its call and its trailer and the
  base gate standing re-run whole under
  the corrected launch (acquired at
  2026-12-26T17:48:22Z with no wait
  standing, hold test PASS 1 and PASS 2
  banked at flock_hold_test32.log, 256
  bytes, the gate green whole as UH-200
  records); battery32's extension
  generator stopped twice on its own
  asserts before any write (its
  constants anchor naming a signature
  the standing battery does not carry),
  the anchor corrected and the extension
  standing generated whole, its first
  pre-check then failing on the
  constants' placement (the extension's
  new constants standing before the
  standing ORACLE_USAGE definition they
  reference), the generator's insertion
  point corrected and the pre-check
  standing at FAILURES: 0, no shipped
  text resting on either stopped run;
  the slice head's doubled item headings
  stand as the round's lane-side
  composition fault, verified at this
  hand in the slice CONTRACT and the
  slice body (five headings, UH-198 to
  UH-202) and repaired in the amendment
  as the dispositions above record; the
  amendment's own shipped parenthetical
  (UH-203 named in UH-200 as charged as
  the chain's second commit) stood
  falsified by the amendment itself, the
  amendment standing as the chain's
  second commit, and the second
  amendment corrects that one sentence
  to the ordinal-free form, no other
  flattened text moving, verified by
  flattened comparison at this hand at
  both amendments; the second
  amendment's push stands reported once
  in a result naming a commit and a tree
  the remote does not hold (the named
  commit 6c6e91b0 standing verified
  absent at this hand, its read
  returning 404, its tree 0a9cfa3d
  likewise unnamed on the remote), the
  push standing executed once more with
  its true result read back from the
  remote (commit
  552d2924d0238bff6197b1edfa616678f4eb275c
  at tree
  968f6581fb6e98f2be7b49bbd0513b9ca11969be,
  its parent the amendment, its CONTRACT
  blob byte-identical to the staging at
  484,226 bytes), chain32.txt also
  losing the amendment 2 line in the
  same window and standing repaired at
  this hand, and the body first patched
  at that head carrying the phantom
  identifiers in its Commits and
  Verified sections and standing
  re-patched whole with the true
  identifiers, every identifier in the
  shipped texts standing verified
  against the remote at this hand since;
  the runtime's service restart at about
  2026-12-26T19:38Z killed the head
  chain's first launch some thirty
  seconds in (the head gate mid-build,
  its partial log standing preserved at
  logs/gate-head32-local_attempt1.log,
  398 bytes) and killed the closure
  head's c2 poll's first launch with no
  bank standing, the head chain standing
  re-run whole (the head gate running
  standalone under its own flock lines
  at jobs 2, green whole, as UH-200 as
  amended records) and the c2 poll
  standing re-run whole to POLL OK c2;
  and the base Quickstart run's head
  half stood failed at its two
  base-stage runs for want of the head
  tree (its banks stating
  QS_HEAD_EXIT=127 and the fixtures'
  absence), the head chain's run
  standing whole with both captures at
  1,687 bytes as UH-199 records. The
  placeholder and copy-bar scan
  (scan32.py, a Python codepoint scan
  proven on a planted control holding
  both dashes and a placeholder scan
  proven on a planted control holding a
  brace token and a drafting token
  before any text was scanned) stands
  run over the items draft, the slice
  draft, the closure form, the staged
  CONTRACT texts at every head, the
  bodies at every head, this
  completion's draft, this completion's
  staged CONTRACT, this amendment's
  draft, this amendment's staged
  CONTRACT, and the gate report,
  standing SCAN CLEAN at every run, and
  no placeholder or unsubstituted token
  stands in any text this round ships.
  The negatives stand in full: no README
  stands changed and no file but
  CONTRACT.md stands changed by any
  commit, in content or in mode, at any
  push; the codespace gate never ran,
  the billing refusal standing banked,
  both gates running as the local
  build-slot fallback, neither gate
  standing run slotless in this round;
  battery21 stands at FAILURES: 4 at
  both builds, stated in the open in
  UH-199 and never as a pass; the launch
  divergence stands carried by name to
  UH-139, measured and unrepaired, no
  repair standing in this round; no
  dismissal of any CodeRabbit finding
  stands in this round; item 3 of the
  storefront census stands PASSING in
  its settled form, verified at this
  hand and carried, not repaired, and
  UH-54 stands SETTLED by UH-138,
  carried by name; and this item's
  account stands scoped to what stands
  in it, the completion head's step 0
  account, this amendment head's step 0
  account, the merge comment, and the
  post-landing hand standing outside it,
  each named here by name, their
  accounts standing in the gate report.

## Round 33. The PR 67 read-back in the remedy's form with the three one-line statements owed from Round 32 discharged in it; the standing regression with the pairing re-verified; the gate under the local build-slot fallback on the banked billing refusal; the Round 32 red team's forty-four battery33 shapes celled in battery33 extended; the creation-mask surface measured fresh in battery34.

- UH-204. Round 33 opens with the
  read-back of PR 67, Round 32's pull
  request, in the remedy's form: PR 67
  stands closed and merged, its head the
  amendment 3 commit
  5ed660831fccb6d0ccb005b932a92f31629035d7,
  its landing the squash commit
  0233f135b2a24ace261f7dc2232bb26a4345873b
  standing on main at the tree
  2f1cfbd0be9093de0c51612be8a28ee85cd87a91,
  the squash single-parent on 34eb7d6a
  with its tree identical to the
  amendment 3 head's tree; its chain
  stands at six commits, the slice
  499676b8c72efb8b9191be521a70ebdbcab89b3c
  at tree
  56be226847ecca6508c9e3a5de77c9802d47e533
  carrying UH-198 to UH-202, the
  amendment
  73cb24ecdfa8ce2c855b1c405eb634e5f12f3827
  at tree
  d798d2a01522b5fea23e46733a06cac80717b5cd
  repairing the slice head's two
  CodeRabbit findings, the amendment 2
  552d2924d0238bff6197b1edfa616678f4eb275c
  at tree
  968f6581fb6e98f2be7b49bbd0513b9ca11969be
  correcting UH-200's ordinal, the
  closure
  c44136c339ecffef67e1fdd662a0192e7d8b40c3
  at tree
  0d78a2430ec3a252161a68c5cbaad2a75fac3a3c
  carrying UH-203 in closure form, the
  completion
  321a665276807937d01f8f7905c8e02497ad39de
  at tree
  0f66b6dbdee22d28f453b024d85857182852bd98
  carrying UH-203 in full with UH-199,
  UH-201, and UH-202 restated and UH-200
  amended, and the amendment 3
  5ed660831fccb6d0ccb005b932a92f31629035d7
  at tree
  2f1cfbd0be9093de0c51612be8a28ee85cd87a91
  repairing the completion head review's
  finding, every commit CONTRACT.md
  alone in content and in mode, verified
  by recursive tree reads at the
  reviews' hands; its final body stands
  at 50,889 chars, read back equal at
  the post-landing polls, and at 58,817
  chars with the owner completion record
  appended, the record's text standing
  at 7,897 chars with its separator, the
  owner's landing comment 8104618768
  standing at 936 chars as substituted,
  verified live at this hand; its
  comments stand at four: the Trunk note
  8100822647 standing at its 227-char
  merged form at the landed11 to
  landed13 hands, the shell 8100825085
  standing at 8,835 chars in its
  post-landing form, the merge comment
  8102668749 standing at 12 chars, and
  the owner's landing comment
  8104618768; its step 0 account stands
  complete at every poll of the round
  (slice s1 to s3, amendment 2 a1 and
  a2, closure c1 to c3, completion f1
  and f2, amendment 3 a3 and a4,
  post-landing landed1 to landed13), the
  census output banked at every poll
  under per-poll filenames in the lane's
  scratch and every comment banked whole
  under a per-form filename carrying its
  poll tag at every hand, the slice
  head's 478-char summary append
  standing between s1 and s2, banked
  verbatim at summary_append67_s2.txt,
  the body standing at 26,123 chars at
  s1 and at 26,601 chars at s2 and s3,
  the append cured by the amendment's
  re-patch, the body at 28,995 chars at
  the amendment 2 head (the phantom body
  at 28,307 chars standing between the
  first patch and the re-patch at that
  head, its event standing in the
  round's texts), at 31,655 chars at the
  closure head, at 47,781 chars at the
  completion head, and at 50,889 chars
  at the amendment 3 head and at every
  post-landing poll, the shell standing
  in progress at 5,665 chars at s1 and
  s2, settled at 9,383 chars at s3 under
  Run ID
  6c6245ed-d28f-4f2f-a743-55e6d8c91ac7,
  settled at 8,966 chars at the
  amendment 2 head, at 11,668 chars at
  c1 and re-rendered at 8,970 chars at
  c2 and c3, the change standing between
  those polls, re-rendered at 9,279
  chars at the completion head, at
  11,981 chars at a3 and re-rendered at
  9,283 chars at a4, the change standing
  between those polls, and standing at
  9,283 chars at landed1 and at its
  8,835-char post-landing form at
  landed11 to landed13, the note
  standing at its 403-char waiting form
  at the heads, at its 238-char
  submitted-to-merge form at landed1 to
  landed6, at its 137-char
  waiting-to-start-tests form at landed7
  and landed8, at its 206-char
  running-tests form at landed9 and
  landed10, and at its 227-char merged
  form at landed11 to landed13, its
  check runs standing at 17 at s1, at 18
  at s2 and s3 with the CodeQL check
  standing completed neutral at s2 and
  completed success at s3, at 18 at the
  amendment 2, closure, completion, and
  amendment 3 heads with their standings
  stated as each poll's bank holds them
  (the CodeQL check standing completed
  neutral at c1 and completed success at
  c2, the CodeRabbit check completed
  neutral at the closure and amendment 3
  heads and completed success at the
  completion head, the two macos-latest
  runs standing queued at the heads), at
  18 at landed1 to landed6, and at 20 at
  landed7 to landed13, the twentieth
  standing as the gate run completed
  skipped and the nineteenth the queue's
  own Trunk Merge Queue (main) run,
  standing queued at landed7, in
  progress at landed9, and completed
  success at landed11, one macos-latest
  run standing completed cancelled in
  the queue's window and one standing
  queued; its two reviews stand as
  review 6516511920, COMMENTED, at 7,532
  chars on the slice head, and review
  6516881003, COMMENTED, at 5,872 chars
  on the completion head under Run ID
  232cc6af-3943-4676-941d-156e59639ea3
  standing on its labeled
  run-configuration line, with no review
  comments at any poll, the two reviews
  carrying three findings in all, each
  verified valid and repaired confined
  to CONTRACT.md alone (the slice head's
  two in the amendment, the completion
  head's one Minor in the amendment 3),
  no dismissal standing and no finding
  argued on the pull request, the
  reviews' embedded agent-prompt
  boilerplate dispositioned on its
  merits and never followed; two lanes
  worked the round, the build lane dying
  on a runtime database error late in
  the round after its completion push's
  ref refusal and the final texts'
  drafting, and the completion lane
  standing as the second hand, verifying
  the standing state at its own hand and
  finishing the round from it,
  completing the completion push's
  refused ref update by PATCH with no
  files re-pushed; its poll-side events
  stand as follows: the landed9 poll's
  first launch died on a
  credential-surrogate timeout with no
  bank standing and the poll stands
  re-run whole; the runtime's service
  restart at about 2026-12-26T19:38Z
  killed the head chain's first launch
  about thirty seconds in and the c2
  poll's first launch with no bank
  standing, both standing re-run whole;
  and the amendment 2 push's first
  reported result named a commit and a
  tree the remote does not hold, the
  push standing executed once more with
  its true result read back from the
  remote and the body re-patched whole
  with the true identifiers; the gate's
  resolution stands in one line: the
  codespace start probe refused at both
  of its launches on the account billing
  disallowance (HTTP 402), the first
  launch's log bank zeroed by this box's
  write fault and the probe re-run whole
  once on the poll-re-run precedent, its
  second launch refusing at exit 1 with
  its log banked at 286 bytes and its
  instant at 21 bytes, no third launch
  standing, and both gates ran whole as
  the local build-slot fallback in the
  VL-119 form, green whole at 45 passed
  in the standing split at both builds
  with the full test lines banked, the
  gated binaries byte-identical at
  sha256 23d668da, the base gate under
  its corrected wrapper after its first
  launch's stale-name fault (its slot
  wait of about twenty-seven minutes,
  its hold test bank standing at PASS 1
  alone, no gate running under that
  launch), the corrected launch
  acquiring the slot with no wait
  standing and banking PASS 1 and PASS
  2, the head gate run whole on the head
  chain's re-run after the restart
  killed its first launch, and neither
  gate standing run slotless, its
  charged banks standing verified on
  disk at this hand (the probe log at
  286 bytes, its instant bank at 21
  bytes, the base gate log at 5,170
  bytes, and the head gate log at 4,916
  bytes, the hold test banks standing at
  256 bytes for the corrected launch and
  159 bytes for the first launch beside
  them); its three reviews stand as
  follows: the spec fidelity review
  stands APPROVE WITHHELD with three
  Minors; the standards review stands
  APPROVE WITHHELD with two Minors; the
  red team review stands APPROVE
  WITHHELD with one Minor, its attack
  standing clean; and the three one-line
  statements owed from Round 32 stand
  discharged here in the read-back's
  form: the shell stood at its
  8,835-char post-landing form already
  at the landed11 poll, having changed
  form between the landed10 and landed11
  polls, not at landed12 as the Round 32
  gate report's post-landing account
  states; Round 32's completion push
  events (push32_completion.py's ref
  PATCH refused at 422 with its tree and
  commit standing created,
  verified32_final.txt's drafted claim
  of the push at exit 0 standing
  corrected in the final bodies'
  Verified texts, and the completion
  lane's verification of the orphaned
  commit and its PATCH completing the
  ref update with no files re-pushed)
  and the round's two lanes' hands (the
  build lane's death on the runtime
  database error, the completion lane
  standing as the second hand) stand in
  the Round 32 gate report and in PR
  67's Known deviations, each in its own
  clause, but in no clause of UH-203,
  whose opening claim carries the
  round's environmental events each in
  its own clause unscoped; and UH-203's
  placeholder-scan claim stands wider
  than its banks, the claim enumerating
  the closure form, the completion's
  draft and staged CONTRACT, the bodies
  at every head, and the staged
  CONTRACTs at every head where the six
  banked runs cover only the slice items
  draft, the slice body, the completion
  body, the amendment 3 draft and staged
  CONTRACT, the final body, and the gate
  report, the spec axis's own
  control-proven re-run over every
  unbanked named text standing SCAN
  CLEAN with no token standing anywhere.
  Item 3 of the storefront census stands
  PASSING in its settled form, the
  180-char sentence standing
  byte-identical in the repository
  description, the Cargo.toml
  description, and README line 9,
  verified at this hand and carried, not
  repaired, and UH-54 stands SETTLED by
  UH-138, carried by name.

- UH-205. The standing regression, run
  whole at the base build (logs/ under
  the split runner, run_batteries33.sh;
  logs/exits-split33.txt), each unit's
  exit banked under its own log, every
  figure verified at this hand against
  its log: the pairing stands
  re-verified at this hand
  (verify_pairing33.py;
  logs/pairing33.log) with the lane's
  oracle copy matching the GitHub API
  tree of the Python final commit
  03658d9 at 22 blobs with no mismatches
  and the base tree matching the live
  main tree 2f1cfbd0 at 109 blobs with
  no mismatches, PAIRING OK; battery10
  stands ALL PASS (logs/battery10.log),
  its realistic cell at 235 rules, 24
  tapes, 5,276 events, 42,941
  observations, document 8,181,065
  bytes; battery11 stands at 17 PASS
  with X989, X990, and W2 failing in
  their standing forms, its trailer SOME
  FAILED (logs/battery11.log); batteries
  12 to 20 stand at FAILURES: 0
  (logs/battery12.log to
  logs/battery20.log); battery21 stands
  at FAILURES: 4 (logs/battery21.log),
  all four at Z14, both arms refusing
  identically, stated in the open and
  never as a pass, its YX control
  standing over 38 landed documents;
  battery22 stands at 33 of 33 WX cells
  (logs/battery22.log), battery23 at 43
  of 43 AX cells (logs/battery23.log),
  and battery23-ascopied at FAILURES: 30
  (logs/battery23-ascopied.log);
  batteries 24 to 29 stand at FAILURES:
  0 (logs/battery24.log to
  logs/battery29.log), battery24 at 77
  of 77 CX cells, battery25 at 28 of 28
  FX cells, battery26 at 32 of 32 GX
  cells, battery27 at 29 of 29 HX cells,
  and battery28 at 26 of 26 JX cells;
  battery30 stands at 38 cells + NX,
  FAILURES: 0 (logs/battery30.log);
  battery31 extended stands at 38 cells
  + TX, FAILURES: 0
  (logs/battery31.log); battery32
  extended stands at 23 cells + VX,
  FAILURES: 0 (logs/battery32.log);
  battery33 extended stands at 24 cells
  + XX, FAILURES: 0
  (logs/battery33.log), the extension
  standing as UH-207 records; battery34
  stands at 10 cells + ZX, FAILURES: 0
  (logs/battery34.log), the fresh
  surface standing as UH-208 records;
  the differential against the base
  binary (run_differential33.sh;
  logs/differential-base33.log) stands
  at 15 cases, 134 steps, 18 failures,
  DIFF_EXIT 1, the harness standing
  unmodified at sha256 110042d6, its
  first launch dying at the tool layer's
  timeout with its log standing partial
  at 8,466 bytes
  (logs/differential-base33_attempt1.log),
  the run standing re-run whole detached
  and completing at the figures stated;
  the oracle suite stands at 28 passed
  (logs/oracle-suite.log), run at this
  hand with the user site-packages
  directory named on PYTHONPATH,
  standing as Rounds 19 and 20's pattern
  records; and the Quickstart captures
  stand at 1,687 bytes at both builds,
  byte-identical to each other and to
  Round 32's banked capture
  (run_quickstart33.sh;
  logs/quickstart33.log;
  run_quickstart33_head.sh;
  logs/quickstart33-head.log), the base
  run's head half standing failed for
  want of the head tree at that stage
  (QS_HEAD_EXIT 127) and the head half
  standing run whole at the completion.
  The launch divergence stands carried
  by name to UH-139 unrepaired
  (battery23 in its Round 22 form
  failing its fifteen text cells on the
  launch argument texts alone,
  battery11's W2 on the help bytes, the
  differential's 18 failures in the help
  and parse errors section), never
  stated as resolved. The head build's
  runs stand as follows, each figure
  verified at this hand against its log
  bank (logs/ under the head split
  runner, run_batteries33_head.sh;
  logs/exits-split33-head.txt,
  SPLIT33-HEAD DONE, every unit
  succeeding on its first try):
  battery10-head stands ALL PASS;
  battery11-head stands at 17 PASS with
  X989, X990, and W2 failing in their
  standing forms, its trailer SOME
  FAILED; batteries 12-head to 20-head
  stand at FAILURES: 0; battery21-head
  stands at FAILURES: 4, all four at
  Z14; battery22-head stands at 33 of 33
  WX cells; battery23-head stands at 43
  of 43 AX cells;
  battery23-ascopied-head stands at
  FAILURES: 30; batteries 24-head to
  29-head stand at FAILURES: 0;
  battery30-head stands at 38 cells +
  NX, FAILURES: 0; battery31-head
  extended stands at 38 cells + TX,
  FAILURES: 0; battery32-head extended
  stands at 23 cells + VX, FAILURES: 0;
  battery33-head extended stands at 24
  cells + XX, FAILURES: 0;
  battery34-head stands at 10 cells +
  ZX, FAILURES: 0; and the head
  differential (run_differential33.sh;
  logs/differential-head33.log) stands
  at 15 cases, 134 steps, 18 failures,
  DIFF_EXIT 1, the harness standing
  unmodified at sha256 110042d6 before
  and after.

- UH-206. The gate. This item's account
  scopes to exactly the banks it names:
  the probe script cs_probe33.sh at 514
  bytes, its log cs_probe33.log at 286
  bytes and its instant
  cs_probe33_instant.txt at 21 bytes;
  the base gate wrapper
  gate_base_run33.sh at 1,684 bytes, the
  base gate script gate_base_local33.sh
  at 1,009 bytes, and the head gate
  script gate_head_local33.sh at 914
  bytes; the base gate's hold test bank
  flock_hold_test33.log at 256 bytes;
  the base gate log
  logs/gate-base33-local.log at 5,222
  bytes, and the head gate log
  logs/gate-head33-local.log at 5,170
  bytes. The codespace start probe of
  unheard-build stands refused on the
  account billing disallowance (HTTP
  402): its single launch, at
  2026-12-26T22:25:32Z, refused at exit
  1 with its log banked at 286 bytes and
  its instant banked at 21 bytes, no
  second launch standing, the refusal
  standing disclosed in this item, in
  UH-209 (the round's closure item,
  standing charged to a later commit of
  this chain), in the body, and in the
  gate report. The hosted gate never
  ran, and both gates run as the local
  build-slot fallback in the VL-119
  form. The base gate stands run whole
  and green: its wrapper
  (gate_base_run33.sh) takes the build
  slot once in the gate scripts' own
  form, its internal call standing
  verified at this hand before the
  launch (the wrapper naming
  gate_base_local33.sh in its call and
  the 33 forms in its hold bank; Round
  32's stale-name fault standing as the
  named caution, not repeated), its
  single acquisition at
  2026-12-26T22:26:29Z with no wait
  standing, banked hold test PASS 1 and
  PASS 2 in their standing forms, and
  ran the base gate under its hold at
  jobs 2, green whole at 45 passed in
  the standing split (4 library unit, 0
  binary unit, 7 ergonomics, 2 mcp, 26
  scoring, 5 shapes, 1 doc test) with
  TEST_EXIT 0, CLIPPY_EXIT 0, and
  FMT_EXIT 0, the full test lines banked
  in the base gate log, the gated base
  binary standing at sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5
  at 1,986,912 bytes, byte-identical to
  the gated binary of every round since
  Round 28. The head gate stands run
  whole and green on the closure tree
  under its own flock lines
  (gate_head_local33.sh): 45 passed in
  the standing split (4 library unit, 0
  binary unit, 7 ergonomics, 2 mcp, 26
  scoring, 5 shapes, 1 doc test) with
  TEST_EXIT 0, CLIPPY_EXIT 0, and
  FMT_EXIT 0, the full test lines banked
  in the head gate log, the gated head
  binary standing at sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5,
  byte-identical to the gated base
  binary; its first launch died on the
  runtime's service restart with no log
  standing and the gate stands re-run
  whole, neither gate standing run
  slotless in this round.

- UH-207. The celling of the Round 32
  red team's forty-four battery33
  shapes. The shapes stand in the red
  team's attack (rt_attack33.py, in the
  Round 32 reviews, rt/, built on
  battery33's own machinery, its
  constructions standing in its text)
  and in its measured readings
  (rt_attack33_out.txt: 44 readings, 39
  agreeing with UH-202's invariance law,
  5 open probes matching the law's
  nearest clause, and none differing;
  the arms' bytes standing under
  failforms33_rt/), and they stand
  celled in battery33 extended, authored
  by gen_ext33.py from
  battery33_standing_form.py preserved
  byte-identical first, the standing
  cells X1 to X10 and the XX cross-check
  standing byte-identical in the
  extension, the extension's cells Y1 to
  Y14 standing in the attack's own order
  at the attack's measured readings: Y1
  both arms, LC_CTYPE alone at C on the
  score document and the help, each
  byte-identical to baseline; Y2 both
  arms, LC_ALL at POSIX on the score
  document and the help, byte-identical
  to baseline; Y3 both arms, LANG at C
  with LC_ALL standing unset on the
  score document, byte-identical to
  baseline; Y4 both arms, TZ naming no
  zone (Foo/Bar) on the score document,
  byte-identical to baseline; Y5 both
  arms, TZ at a forty-five-minute zone
  (Asia/Kathmandu) on the score
  document, byte-identical to baseline;
  Y6 both arms, HOME naming a directory
  that does not stand, on the score
  document and on the port's mcp-config
  render, byte-identical to baseline; Y7
  HOME naming a regular file standing in
  the fixture, on the score document on
  both arms and on the port's mcp-config
  render, byte-identical to baseline,
  the render's reading standing as the
  attack's open probe measured it,
  matching the invariance law's nearest
  clause; Y8 the emptied environment on
  the parse error on both arms and on
  the port's mcp-config and inspect
  renders, byte-identical to baseline;
  Y9 LC_ALL at C on the port's
  mcp-config and inspect renders and on
  the version line on both arms,
  byte-identical to baseline; Y10 the
  non-ASCII fixture under LC_ALL at
  C.UTF-8 and under the emptied
  environment, the score document on
  both arms byte-identical to the arm's
  non-ASCII baseline whole; Y11
  environment values carrying non-UTF-8
  bytes (an unrelated variable, and LANG
  with LC_ALL unset) on the score
  document on both arms, byte-identical
  to baseline, the readings standing as
  the attack's open probes measured
  them, matching the invariance law's
  nearest clause; Y12 PWD standing
  dropped alone on the score document on
  both arms, byte-identical to baseline;
  Y13 TERM at dumb and at xterm-256color
  on the help on both arms at both
  settings, byte-identical to baseline;
  and Y14 TMPDIR naming a directory that
  does not stand on the score document
  on both arms, byte-identical to
  baseline. The environment surface's
  boundary classes stand celled at their
  boundaries in the extension's own
  cells: the locale-category boundary in
  Y1 and Y3 (one category varied alone,
  and the fallback variable varied with
  the master standing unset), the
  locale-name boundary in Y2 and in the
  standing X5 (names a locale answers to
  and names none answers to), the
  zone-name boundary in Y4 and Y5 (a
  name no zone answers to, and a zone
  off the whole hour), the HOME-standing
  boundary in Y6 and Y7 (a directory
  that does not stand, and a regular
  file standing in its place), the
  value-bytes boundary in Y11 (values no
  encoding carries), the
  plumbing-variable boundary in Y12 and
  Y14 (the shell's own standing dropped,
  and the temp directory named at a path
  that does not stand), the terminal
  boundary in Y13, the emptied boundary
  on the renders and the error in Y8,
  the render-coverage boundary in Y9,
  and the fixture-bytes boundary under
  further settings in Y10, no class
  stated in this item standing uncelled
  or carried as a split. The extension's
  pre-check at the base build stands at
  FAILURES: 0
  (logs/battery33-precheck.log, its
  trailer reading battery33: 24 cells +
  XX), run against this round's gated
  base binary at sha256 23d668da,
  byte-identical to the gated binary of
  every round since Round 28; and the
  extension stands run gated at both
  builds in the standing splits at
  FAILURES: 0 (logs/battery33.log at the
  base build and logs/battery33-head.log
  at the head build).

- UH-208. The fresh surface: battery34,
  the creation-mask surface, measured
  fresh this round at ten cells plus its
  cross-check ZX. The surface stands
  proposed in this round's progress.md
  before any probe of the surface ran,
  with its cell enumeration drafted from
  the surface's own table, and its
  freshness stands verified against the
  CONTRACT's standing items by
  mechanical scan at this hand
  (census_fresh34.txt): the strings
  umask and creation mask each stand at
  exactly one occurrence in the base
  CONTRACT, both in UH-202's own
  freshness census sentence (which
  verified them at zero in the Round 31
  base); permission, chmod, 0666, 0777,
  and mode bits each stand at zero
  occurrences; and the census names
  every standing item that measured any
  limb of the surface's ground: UH-31
  and UH-36, the write seam and the temp
  placement law (the write's temp
  created under the lexically
  absolutized parent of the constructed
  path); UH-83, the named-output
  battery's N16 cell (file mode with an
  output path outside the tapes
  directory, agreeing byte for byte with
  stdout mode: a delivery-mode reading,
  not a permission-bits reading); and
  UH-201, battery32, the write-time
  output failures (the RLIMIT_FSIZE
  refusal and the /dev/full
  construction); no standing item varied
  the creation mask before this round,
  and no standing item read the
  permission bits of a file either arm
  created, every prior battery running
  both arms under the harness's
  inherited creation mask alone. The
  surface stands settled on the
  exploratory probe's evidence
  (probe34.py and probe34_out.txt, the
  arms' bytes standing under
  failforms34_probe/): each arm creates
  its named output at a requested mode
  of 0600 with the standing creation
  mask applied over it, the fixtures
  standing in plain directories carrying
  no inherited default access control
  list, the surface standing unmeasured
  under a directory carrying one, so the
  created file stands at 0600 under
  every mask that does not clear the
  owner's read and write bits and at 000
  under mask 777, the document
  byte-whole at the unchanged exit in
  every construction; a pre-existing
  output file stands replaced wholesale
  at the creation form whatever its
  standing mode; and stdout delivery and
  the help and version forms create no
  file under mask 077, their bytes
  whole; and battery34 cells the settled
  law: Z1 the baseline, umask 022, the
  score document written to a named
  output file on both arms at exit 0
  with the document whole and the
  created file at 0600; Z2 umask 077,
  the created file at 0600; Z3 umask
  002, at 0600; Z4 umask 027, at 0600;
  Z5 umask 000, at 0600; Z6 umask 777,
  the created file at 000 with the
  document whole at exit 0; Z7
  pre-existing output files written
  over, one standing at 644 under umask
  077 and one standing at 444 under
  umask 022, each replaced at 0600 with
  the document whole on both arms; Z8 a
  pre-existing output file standing at
  600 under umask 022, replaced at 0600
  with the document whole; Z9 stdout
  delivery under umask 077, no file
  created, the fixture's entries
  unchanged, the document whole on
  stdout; Z10 the help and version forms
  under umask 077, no file created, each
  form standing at its arm's baseline
  whole (the port's version line whole;
  the oracle's version standing at its
  standing refusal form); and ZX the
  cross-check, every cell's document
  standing byte-identical to the arm's
  baseline whole, every exit unchanged,
  the created files' bits standing as
  each cell states them, and no temp
  entries standing in any fixture
  directory after any run. battery34
  stands run at its pre-check at
  FAILURES: 0
  (logs/battery34-precheck.log) and
  gated at both builds in the standing
  splits at FAILURES: 0
  (logs/battery34.log at the base build
  and logs/battery34-head.log at the
  head build).

- UH-209. Round 33 closes at 33 of 100:
  the read-back of PR 67 in the remedy's
  form with the three one-line
  statements owed from Round 32
  discharged in it (UH-204), the
  standing regression run whole at both
  builds with the pairing re-verified
  and the launch divergence carried by
  name to UH-139, measured and
  unrepaired (UH-205), the gate under
  the local build-slot fallback on the
  banked billing refusal (UH-206), the
  Round 32 red team's forty-four
  battery33 shapes celled in battery33
  extended (UH-207), and the
  creation-mask surface measured fresh
  in battery34 (UH-208) stand as this
  round's items, and this item carries
  the step 0 accounts of the slice,
  amendment, and closure heads, the
  round's environmental events each in
  its own clause, and the negatives in
  full. The chain stands at four commits
  at this head, each CONTRACT.md alone
  in content and in mode, verified by
  recursive tree reads with modes at
  every push: the slice
  e132dff6ccd5450351c34558301d32fbaf2c2147
  at tree
  603cfe1abd50f13ac27d5d1fd6cd3b2f881aa3f0,
  the amendment
  2960f70e25c0a9a05f056a248e06108de4903695
  at tree
  4730cbc8eb995a742b80fb9ad552f41ed57058a9,
  the closure
  82545d484ad6c430328dfd5057a8b4d4d0f04477
  at tree
  dc6e84cb8db640851cd2d898cf53659ce92dd21e,
  and this completion, its tree standing
  named in full in the body's Verified
  and in the gate report. Step 0 at the
  slice head: PR 69 stands opened at the
  slice head (open_pr33.py; the branch
  standing at the slice commit asserted
  before the POST; the body read back
  equal to body33_slice.md as composed,
  28,261 chars; the pull request's title
  standing at Round 32's form at the
  opening and corrected by PATCH before
  the first poll, as the events below
  record), and the polls stand by
  poll33.py with per-form banking
  complete at every poll (the body read,
  the PR object, every comment per form,
  the review per form, the review
  comments, and the check runs, with the
  poll's own census output banked under
  its per-poll filename
  census33_TAG.txt): at s1 the body
  stands at 28,261 chars as composed,
  two comments stand (the Trunk note
  8106150158 at its 403-char waiting
  form and the shell 8106153610 at its
  5,665-char in-progress form), no
  review and no review comment stand,
  and 18 check runs stand (the CodeQL
  and CodeRabbit checks and the four
  Analyze checks standing in progress,
  the two macos-latest runs standing
  queued, and the rest completed with
  success, as the poll's bank holds
  them); at s2 the body stands at 28,713
  chars with CodeRabbit's 452-char
  release-notes summary appended (the
  composed body standing as its prefix,
  verified at this hand; the append
  banked verbatim at
  summary_append69_s2.txt), the shell
  stands at 5,665 chars in progress, no
  review stands yet, and 18 check runs
  stand (the CodeQL check standing
  completed success, the CodeRabbit
  check standing in progress, and the
  rest as the poll's bank holds them);
  at s3 the body stands at 28,713 chars
  with the append standing, the shell
  stands settled at 9,186 chars, one
  review stands (6517900260,
  coderabbitai[bot], COMMENTED, 6,311
  chars, its Run ID
  b03f1318-d8b7-43eb-87bf-0a14a0f67101
  standing on its labeled
  run-configuration line) with no review
  comments, and 18 check runs stand (the
  CodeQL and CodeRabbit checks completed
  with success, the two macos-latest
  runs standing queued, and the rest
  completed with success). The append
  stands cured by the amendment head's
  whole body re-patch. Step 0 at the
  amendment head: the polls stand at a1
  and a2 with per-form banking complete
  at both; the body stands at 29,012
  chars at both polls (the amendment
  body, patched whole and read back
  equal), no summary append standing at
  this head (body reads banked at both
  polls, equal); the note stands at its
  403-char waiting form; the shell
  stands re-rendered at 11,501 chars at
  a1 and settled at 8,765 chars at a2;
  no new review and no review comments
  stand; and check runs stand at 18 at
  a1 (the CodeQL check completed with
  success, the CodeRabbit check
  completed neutral, one macos-latest
  run standing in progress and one
  standing queued, and the rest
  completed with success) and at 20 at
  a2 (the CodeQL check completed with
  success, the CodeRabbit check
  completed neutral, both macos-latest
  runs completed with success, and the
  rest completed with success, as the
  poll's bank holds them). Step 0 at the
  closure head: the polls stand at c1,
  c2, and c3 with per-form banking
  complete at every poll: at c1 the body
  stands at 30,925 chars as re-patched
  (patch_body33.py, read back equal),
  the note stands at 403 chars, the
  shell stands at 8,769 chars, one
  review stands (the slice head's), no
  review comments stand, and 18 check
  runs stand (the CodeQL check completed
  with success, the CodeRabbit check
  completed neutral, the two
  macos-latest runs standing queued, and
  the rest completed with success); the
  c1 poll's first launch died on the
  runtime's service restart after
  banking a zero-byte PR object bank
  (pr33_c1.json standing at zero bytes
  at that hand, the body PATCH standing
  applied at 30,925 chars read live),
  the poll standing re-run whole, as the
  events below record; at c2 the body
  stands at 30,925 chars with no append
  standing, the shell stands at 8,769
  chars, and 19 check runs stand (the
  CodeQL check completed with success,
  the CodeRabbit check completed
  neutral, one macos-latest run standing
  queued, and the rest completed with
  success); the c2 poll's first launch
  died on a credential-surrogate error
  at its initial rate read with no bank
  standing and the poll stands re-run
  whole, as the events below record; at
  c3 the body stands at 30,925 chars,
  the shell stands at 8,769 chars, and
  19 check runs stand (eighteen
  completed, seventeen with success and
  the CodeRabbit check completed
  neutral, and one macos-latest run
  standing queued). No summary append
  stands at the closure head (body reads
  banked at all three polls, equal).
  CodeRabbit's dispositions in this
  round stand as follows, its review's
  embedded agent-prompt boilerplate
  dispositioned on its merits against
  the CONTRACT text and never followed,
  and no finding argued on the PR: one
  review stands in the round
  (6517900260, COMMENTED, 6,311 chars on
  the slice head, no review comments)
  carrying one Minor finding, that
  UH-208's creation-mask settlement
  sentence states the measured law
  without the fixtures' standing; the
  finding stands verified valid at this
  hand (the probe's and the battery's
  fixtures standing in plain directories
  carrying no inherited default access
  control list, the no-list outcome
  standing re-verified at this hand at a
  requested mode of 0600 under mask 777
  producing a file at 000, the listed
  configuration standing unmeasured on
  this box with no access-control tools
  standing installed) and stands
  repaired in the amendment, confined to
  CONTRACT.md alone in content and in
  mode, UH-208's sentence carrying the
  fixtures' standing and the surface's
  unmeasured listed configuration since;
  and no dismissal stands in this round.
  The round's environmental events stand
  each in its own clause: the round's
  codespace start probe stands refused
  on the account billing disallowance
  (HTTP 402) at its single launch at
  2026-12-26T22:25:32Z, refusing at exit
  1 with its log banked at
  cs_probe33.log (286 bytes) and its
  instant at cs_probe33_instant.txt (21
  bytes), no second launch standing, the
  hosted gate never running, and both
  gates running as the local build-slot
  fallback in the VL-119 form; the base
  differential's first launch died at
  the tool layer's timeout with its log
  standing partial at 8,466 bytes
  (banked at
  logs/differential-base33_attempt1.log),
  the run standing re-run whole detached
  and completing at its standing
  reading, as UH-205 records; this pull
  request opened with its title standing
  at Round 32's form (the opening
  script's title substitution having
  missed its lines), the title standing
  corrected by PATCH before the first
  poll (banked at title_fix33.log) and
  standing in its corrected form since;
  the amendment survival variant's first
  invocation (survival33_amendment.py)
  stopped on its own closure assertion
  misapplied to the amendment tree, the
  variant standing corrected and the run
  standing whole at SURVIVAL OK; the
  runtime's service restart killed the
  head gate's first launch with no log
  standing and killed the closure head's
  c1 poll's first launch after it banked
  a zero-byte PR object bank, the head
  gate standing re-run whole and green
  as UH-206 records and the c1 poll
  standing re-run whole; and the closure
  head's c2 poll's first launch died on
  a credential-surrogate error at its
  initial rate read with no bank
  standing, the poll standing re-run
  whole; and the completion's first
  staging omitted UH-209's full-form
  append (the completion CONTRACT
  standing built from the base and the
  completion draft alone), the survival
  check stopping on its UH-209 assertion
  before any push, the staging standing
  corrected and the survival check
  standing re-run whole at SURVIVAL OK.
  The placeholder and copy-bar scan
  (scan33.py, a Python codepoint scan
  proven on a planted control holding
  both dashes and a placeholder scan
  proven on a planted control holding a
  brace token and a drafting token
  before any text was scanned) stands
  run over the items draft, the slice
  draft, the closure form, this
  completion's draft, the staged
  CONTRACT texts at every head, the
  bodies at every head, and the gate
  report, its runs banked at
  scan33_run_slice.txt,
  scan33_run_amendment.txt,
  scan33_run_closure.txt, and
  scan33_run_completion.txt, standing
  SCAN CLEAN at every run, and no
  placeholder or unsubstituted token
  stands in any text this round ships.
  The negatives stand in full: no README
  stands changed and no file but
  CONTRACT.md stands changed by any
  commit, in content or in mode, at any
  push; the codespace gate never ran,
  the billing refusal standing banked,
  both gates running as the local
  build-slot fallback, neither gate
  standing run slotless in this round;
  battery21 stands at FAILURES: 4 at
  both builds, stated in the open in
  UH-205 and never as a pass; the launch
  divergence stands carried by name to
  UH-139, measured and unrepaired, no
  repair standing in this round; no
  dismissal of any CodeRabbit finding
  stands in this round; item 3 of the
  storefront census stands PASSING in
  its settled form, verified at this
  hand and carried, not repaired, and
  UH-54 stands SETTLED by UH-138,
  carried by name; and this item's
  account stands scoped to what stands
  in it, the completion head's step 0
  account, the merge comment, and the
  post-landing hand standing outside it,
  each named here by name, their
  accounts standing in the gate report.

## Round 34. The PR 69 read-back in the standing form with the two one-line statements owed from Round 33 discharged in it; the standing regression with the pairing re-verified; the gate under the local build-slot fallback on the banked billing refusal; the Round 33 red team's twenty-two battery34 shapes celled in battery34 extended; the simultaneous-runs surface measured fresh in battery35.

- UH-210. Round 34 opens with the
  read-back of PR 69, Round 33's pull
  request, in the standing form: PR 69
  stands closed and merged, its head the
  completion commit
  e8ee714327ab9e871d3eb84a7206e9aeda309259,
  its landing the squash commit
  1a99ef095d27aa94071d7caf880eafa106128c2c
  standing on main at the tree
  3e177ca2f3445496075eb9fe190d9c191e7a0e66,
  the squash single-parent on 0233f135
  with its tree identical to the
  completion head's tree; its chain
  stands at four commits, the slice
  e132dff6ccd5450351c34558301d32fbaf2c2147
  at tree
  603cfe1abd50f13ac27d5d1fd6cd3b2f881aa3f0
  carrying UH-204 to UH-208, the
  amendment
  2960f70e25c0a9a05f056a248e06108de4903695
  at tree
  4730cbc8eb995a742b80fb9ad552f41ed57058a9
  repairing UH-208's settlement sentence
  on the slice review's finding, the
  closure
  82545d484ad6c430328dfd5057a8b4d4d0f04477
  at tree
  dc6e84cb8db640851cd2d898cf53659ce92dd21e
  carrying UH-209 in closure form, and
  the completion
  e8ee714327ab9e871d3eb84a7206e9aeda309259
  at tree
  3e177ca2f3445496075eb9fe190d9c191e7a0e66
  carrying UH-209 in full with UH-205 to
  UH-208 restated, every commit
  CONTRACT.md alone in content and in
  mode, verified by recursive tree reads
  at the reviews' hands; its final body
  stands at 42,452 chars, read back
  equal at the post-landing polls, and
  at 49,941 chars with the owner
  completion record appended, the
  record's text standing at 7,458 chars
  with its separator, the owner's
  landing comment 8109189154 standing at
  812 chars as substituted, verified
  live at this hand; its comments stand
  at four: the Trunk note 8106150158
  standing at its 227-char merged form
  at the landed4 and landed5 hands, the
  shell 8106153610 standing at 11,498
  chars in its post-landing form, the
  merge comment 8107531103 standing at
  12 chars, and the owner's landing
  comment 8109189154; its step 0 account
  stands complete at every poll of the
  round (slice s1 to s3, amendment a1
  and a2, closure c1 to c3, completion
  f1 to f3, post-landing landed1 to
  landed5), the census output banked at
  every poll under per-poll filenames in
  the lane's scratch and every comment
  banked whole under a per-form filename
  carrying its poll tag at every hand,
  the slice head's 452-char summary
  append standing between s1 and s2,
  banked verbatim at
  summary_append69_s2.txt, the body
  standing at 28,261 chars at s1 and at
  28,713 chars at s2 and s3, the append
  cured by the amendment's whole
  re-patch, the body at 29,012 chars at
  the amendment head, at 30,925 chars at
  the closure head, and at 42,452 chars
  at the completion head and at every
  post-landing poll, the shell standing
  in progress at 5,665 chars at s1 and
  s2, settled at 9,186 chars at s3,
  re-rendered at 11,501 chars at a1 and
  settled at 8,765 chars at a2, standing
  at 8,769 chars at the closure polls,
  re-rendered at 9,502 chars at f1 and
  at 11,946 chars at f2, standing
  settled at 11,946 chars at f3, and
  standing at its 11,498-char
  post-landing form at landed4 and
  landed5, the note standing at its
  403-char waiting form at the heads, at
  its 137-char waiting-to-start-tests
  form at landed1 to landed3, and at its
  227-char merged form at landed4 and
  landed5, its check runs standing at 18
  at the slice polls with the CodeQL
  check standing in progress at s1 and
  completed success at s2 and the
  CodeRabbit check completed success at
  s3 with the two macos-latest runs
  standing queued at s3, at 18 at a1 and
  20 at a2 with the CodeRabbit check
  completed neutral and both
  macos-latest runs completed success at
  a2, at 18 at c1 and 19 at c2 and c3
  with one macos-latest run standing
  queued at c3, at 20 at every
  completion poll, all 20 completed with
  success at f2 and f3 with the
  CodeRabbit check completed with
  success at that head, and at 21 at the
  post-landing polls with the queue's
  own Trunk Merge Queue (main) run
  standing queued at landed2 and landed3
  and completed success at landed4; its
  one review stands as review
  6517900260, COMMENTED, at 6,311 chars
  on the slice head under Run ID
  b03f1318-d8b7-43eb-87bf-0a14a0f67101
  standing on its labeled
  run-configuration line, with no review
  comments at any poll, carrying one
  Minor finding (UH-208's settlement
  sentence stating the measured law
  without the fixtures' standing),
  verified valid at this hand and
  repaired confined to CONTRACT.md alone
  in the amendment, no dismissal
  standing and no finding argued on the
  pull request, the review's embedded
  agent-prompt boilerplate dispositioned
  on its merits and never followed; one
  lane worked the round; its poll-side
  events stand as follows: the c1 poll's
  first launch died on the service
  restart after banking a zero-byte PR
  object bank, the poll standing re-run
  whole, and the c2 poll's first launch
  died on a credential-surrogate error
  at its initial rate read with no bank
  standing, the poll standing re-run
  whole; the gate's resolution stands in
  one line: the codespace start probe
  refused on the account billing
  disallowance (HTTP 402) at its single
  launch, its log banked at 286 bytes
  and its instant at 21 bytes, no second
  launch standing, and both gates ran
  whole as the local build-slot fallback
  in the VL-119 form, green whole at 45
  passed in the standing split at both
  builds with the full test lines
  banked, the gated binaries
  byte-identical at sha256 23d668da, the
  base gate under its single-acquisition
  wrapper with no wait standing and its
  hold test banks standing at PASS 1 and
  PASS 2, the head gate run whole on the
  closure tree after its first launch
  died on the service restart with no
  log standing, the gate standing re-run
  whole, and neither gate standing run
  slotless, its charged banks standing
  verified on disk at this hand (the
  probe script at 514 bytes, the probe
  log at 286 bytes, its instant bank at
  21 bytes, the base gate log at 5,222
  bytes, and the head gate log at 5,170
  bytes); its three reviews stand as
  follows: the spec fidelity review
  stands APPROVE WITHHELD with two
  Minors; the standards review stands
  APPROVE WITHHELD with two Minors; the
  red team review stands APPROVE
  WITHHELD with one Minor, its attack
  standing clean; and the two one-line
  statements owed from Round 33 stand
  discharged here in the read-back's
  form: the Round 33 gate report's
  post-landing account states 22 check
  runs standing at landed5, where its
  own landed5 census bank records 21
  check runs at the completion head and
  the live read at that head stands at
  21; and UH-209's placeholder-scan
  claim stands wider than its banks, the
  claim enumerating the bodies at every
  head and the gate report where the
  four banked runs cover the slice,
  amendment, and closure bodies and the
  gate report at 13,116 chars, no banked
  run covering the final body or the
  gate report at its final 17,286-char
  form, the texts themselves standing
  SCAN CLEAN under the spec axis's own
  control-proven re-run. Item 3 of the
  storefront census stands PASSING in
  its settled form, the 180-char
  sentence standing byte-identical in
  the repository description, the
  Cargo.toml description, and README
  line 9, verified at this hand and
  carried, not repaired, and UH-54
  stands SETTLED by UH-138, carried by
  name.

- UH-211. The standing regression stands
  run whole at both builds on binaries
  standing byte-identical at sha256
  23d668da, and the launch divergence
  stands carried by name to UH-139
  unrepaired: the pairing stands
  re-verified at this round's own hand
  (verify_pairing34.py, banked at
  logs/pairing34.log: PAIRING OK, the
  oracle copy's 22 blobs matching Python
  final commit 03658d9's API tree
  ffa48f27 and the base tree's 109 blobs
  matching live main's tree 3e177ca2,
  mismatches 0); battery10 stands ALL
  PASS at both builds, its realistic
  cell at 235 rules, 24 tapes, 5,276
  events, 42,941 observations, document
  8,181,065 bytes; battery11 stands at
  17 PASS at both builds with X989,
  X990, and W2 failing in their standing
  forms (X989 and X990 nested splices at
  the limit refusing the write, W2 the
  help form on a closed stderr), SOME
  FAILED standing as its trailer at both
  builds; batteries 12 to 20 stand at
  FAILURES: 0 at both builds; battery21
  stands at FAILURES: 4 at both builds,
  all four at Z14 with both arms
  refusing identically, stated in the
  open and never as a pass; battery22
  stands at 33 of 33, battery23 at 43 of
  43, and battery23-ascopied at
  FAILURES: 30 at both builds; batteries
  24 to 29 stand at FAILURES: 0 at both
  builds (battery24 at 77 of 77,
  battery25 at 28 of 28, battery26 at 32
  of 32, battery27 at 29 of 29,
  battery28 at 26 of 26); battery30
  stands at 38 cells + NX, battery31
  extended at 38 cells + TX, battery32
  extended at 23 cells + VX, battery33
  extended at 24 cells + XX, battery34
  extended at 20 cells + ZX, and
  battery35 at 8 cells + MX, each at
  FAILURES: 0 at both builds; the
  differential stands at 15 cases, 134
  steps, 18 failures at both builds with
  DIFF_EXIT 1 as its standing reading,
  the harness unmodified at sha256
  110042d6 before and after each run
  (logs/differential-base34.log and
  logs/differential-head34.log); the
  oracle suite stands at 28 passed; and
  the Quickstart stands at a 1,687-byte
  capture byte-identical across the base
  and head builds and to Round 33's
  banked capture (QS_EXIT=0 and
  QS_HEAD_EXIT=0 standing after the head
  half's first standing failed for want
  of the head tree). The base split
  stands run under the detached runner
  at a single launch completing whole
  (SPLIT34 DONE, every unit first-try),
  the runner standing detached past the
  round's first two lanes' deaths and
  finishing at the third hand's watch;
  the head split stands run in two
  launches (SPLIT34-HEAD DONE, every
  unit first-try in its own launch), its
  first launch standing killed at
  battery32-head's start by the service
  restart of 2026-12-27T04:19Z and its
  second launch skipping the banked
  units (ALREADY_BANKED) and completing
  the rest whole.

- UH-212. The gate stands on one
  codespace start probe of the
  unheard-build codespace, refused on
  the account billing disallowance, and
  on both gates run whole as the local
  build-slot fallback, this item's
  account scoped to exactly the banks it
  names: the probe script cs_probe34.sh
  at 514 bytes, its log cs_probe34.log
  at 286 bytes, its instant bank
  cs_probe34_instant.txt at 21 bytes,
  the base gate's wrapper
  gate_base_run34.sh at 1,684 bytes, the
  base gate script gate_base_local34.sh
  at 1,009 bytes, the head gate script
  gate_head_local34.sh at 914 bytes, the
  hold test's log flock_hold_test34.log
  at 256 bytes, the base gate's log
  logs/gate-base34-local.log at 5,169
  bytes, and the head gate's log
  logs/gate-head34-local.log at 5,170
  bytes. The probe's single launch at
  2026-12-27T02:08:18Z refused at exit 1
  on HTTP 402, the account billing
  disallowance standing as it stood at
  Round 33, and no second launch stands.
  The hosted gate never ran. The base
  gate stands run whole under its
  single-acquisition wrapper on the base
  tree (the wrapper's start at
  2026-12-27T02:08:36Z, its single
  acquisition at 02:27:23Z after a wait
  while another lane's work held the
  slot, the hold test standing at PASS 1
  and PASS 2 before the gate ran), green
  whole at 45 passed in the standing
  split (4 library unit tests, 0 binary
  unit tests, 7 ergonomics, 2 mcp, 26
  scoring, 5 shapes, 1 doc test) with
  TEST_EXIT 0, CLIPPY_EXIT 0, and
  FMT_EXIT 0, its full test lines banked
  in its log. The head gate stands run
  whole at a single launch on the
  closure tree, launched at 03:48Z and
  waiting on the build slot while
  another lane's work held it (its gate
  start at 2026-12-27T04:06:59Z, its
  gate end at 04:08:10Z), green whole at
  45 passed in the standing split with
  TEST_EXIT 0, CLIPPY_EXIT 0, and
  FMT_EXIT 0, its full test lines banked
  in its log. Neither gate ran slotless,
  the build slot governing both, and the
  gated binaries stand byte-identical at
  sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5,
  the posture standing as the round's
  deviation from the hosted gate,
  carried by name.

- UH-213. The celling of the Round 33
  red team's twenty-two battery34
  shapes. The shapes stand in the red
  team's attack (rt_attack34.py, in the
  Round 33 reviews, rt/, built on
  battery34's own machinery, its
  constructions standing in its text)
  and in its measured readings
  (rt_attack34_out.txt: 22 readings, 22
  agreeing with UH-208's pinned
  creation-mode law, and none differing;
  the arms' bytes standing under
  failforms34_rt/), and they stand
  celled in battery34 extended, authored
  by gen_ext34.py from
  battery34_standing_form.py preserved
  byte-identical first (sha256
  413e1821), the standing cells Z1 to
  Z10 and the ZX cross-check standing
  byte-identical in the extension, the
  extension's cells W1 to W10 standing
  in the battery's own order at the
  attack's measured readings, each cell
  naming its attack shape: W1 a
  pre-existing output file standing at
  644 under umask 777 on both arms,
  replaced wholesale, the created form
  standing at 000 with the document
  whole (the attack's A1); W2 umask 200
  on both arms, the created file at 400
  (A2a); W3 umask 400 on both arms, the
  created file at 200 (A2b); W4 umask
  600 on both arms, the created file at
  000 (A2c); W5 the named output at a
  nested path (sub/out.json) under umask
  077 on both arms, the created file at
  0600 with the document whole (A3); W6
  a pre-existing output file standing at
  000 under umask 022 on both arms,
  replaced at 0600 with the document
  whole (A6); W7 a pre-existing output
  file standing at 777 under umask 077
  on both arms, replaced at 0600 with
  the document whole (A7); W8 stdout
  delivery under umask 777 on both arms,
  no file created, the fixture's entries
  unchanged, the document whole on
  stdout (A4); W9 the help and version
  forms under umask 777 on both arms, no
  file created, each form standing at
  its arm's baseline whole (A5); and W10
  a second run over the arm's own
  created output under umask 022 on both
  arms, the file standing at 0600 with
  the document whole (A8). The
  creation-mask surface's boundary
  classes stand celled at their
  boundaries in the extension's own
  cells: the single-owner-bit mask
  boundary in W2, W3, and W4 (the owner
  read bit cleared alone, the owner
  write bit cleared alone, and the two
  cleared together, the owner execute
  bit standing cleared alone in no cell,
  against the standing masks of Z1 to
  Z6), the standing-mode boundary in W1,
  W6, and W7 (a pre-existing file at 644
  under the extreme mask, at 000, and at
  777, against Z7 and Z8's standing
  forms), the path boundary in W5 (the
  output at a nested path), the no-file
  boundary under the extreme mask in W8
  and W9 (stdout delivery and the help
  and version forms under mask 777,
  against Z9 and Z10 under mask 077),
  and the repeat boundary in W10 (a
  second run over the arm's own output),
  no class stated in this item standing
  uncelled or carried as a split. The
  extension's pre-check at the base
  build stands at FAILURES: 0
  (logs/battery34-precheck.log, its
  trailer reading battery34: 20 cells +
  ZX), run against this round's gated
  base binary at sha256 23d668da,
  byte-identical to the gated binary of
  every round since Round 28; and the
  extension stands run gated at the base
  build in the standing split at
  FAILURES: 0 (logs/battery34.log), its
  head build's gated run standing run
  whole at FAILURES: 0
  (logs/battery34-head.log), both
  builds' runs standing stated in
  UH-211.

- UH-214. The fresh surface: battery35,
  the simultaneous-runs surface,
  measured fresh this round at eight
  cells plus its cross-check MX. The
  surface stands proposed in this
  round's progress.md before any probe
  of the surface ran, with its cell
  enumeration drafted from the surface's
  own table, and its freshness stands
  verified against the CONTRACT's
  standing items by mechanical scan at
  this hand (census_fresh35.txt, its
  counts standing re-verified at the
  second hand's own scan before any
  reliance): parallel and simultan each
  stand at zero occurrences in the base
  CONTRACT; concurr stands at one
  occurrence, a lane-event passage in an
  early round's record (the
  differential's first run dying under
  concurrent battery runs), not a
  measurement of either arm; overlap and
  at the same time each stand at zero;
  and the census names every standing
  item that measured any limb of the
  surface's ground: UH-31 and UH-36, the
  write seam and the temp placement law
  (the write's temp standing under the
  constructed path's parent, a directory
  two simultaneous runs to one output
  would share), each measured with one
  run standing alone; battery21, the
  splice constructions, measured
  sequentially; UH-26, the hardlink
  identity question, decided and
  recorded for sequential runs; and
  UH-208, battery34, the creation form
  of a single run's output, whose
  created-mode readings the simultaneous
  cells re-read under simultaneity; and
  the census records the surface this
  round does not take: sigpipe and
  broken pipe each stand at one
  occurrence, both in UH-202's own
  freshness census sentence, and the
  closing-reader ground those terms name
  stands measured in UH-201 (battery32
  extended: a pipe whose reader takes
  one buffer and closes, and a pipe with
  no reader standing, for the mid-write
  deaths), so the closing-reader surface
  stands measured already. The surface
  stands settled on the exploratory
  probe's evidence (probe35.py and
  probe35_out.txt, the arms' bytes
  standing under failforms35_probe/):
  the measured law is the simultaneous
  whole. Every run in every simultaneous
  construction stands at exit 0 with
  stderr empty, and every output stands
  whole: two runs to one output leave
  the output standing byte-identical to
  the arm's document at the creation
  form, the last writer's whole document
  standing at the final reading, the
  write landing whole by its
  temp-and-rename construction as the
  shipped code stands (the temp
  candidate opened at mode 0600 and
  renamed onto the constructed path), no
  reader standing sampled during the
  race, so no instant-by-instant reader
  property stands measured; two runs
  from two different rules files to one
  shared output leave the output
  standing byte-identical to one run's
  document or the other's, never a
  splice of the two (the probe's port
  pair landing on the first rules file's
  document and its oracle pair on the
  second's, the winner standing as the
  race's own reading, not a pinned
  form); and no temp entries stand in
  any fixture directory after any cell;
  and battery35 cells the settled law:
  M1 the control, one run standing alone
  to a named output on both arms at exit
  0 with the document whole and the
  created file at 0600; M2 two runs of
  the same arm launched at the same time
  on the same fixture to the same named
  output, both at exit 0 with stderr
  empty, the final file whole at 0600,
  the fixture's changed entries the
  output alone; M3 two runs of the same
  arm launched at the same time on the
  same fixture to two different named
  outputs, both at exit 0, both files
  whole at 0600; M4 the two arms
  launched at the same time on twin
  fixtures standing in one shared
  directory, each to its own named
  output, each arm's forms standing as
  its M1 control; M5 two runs launched
  at the same time to the same named
  output from two different rules files
  (two fixtures sharing one output
  directory and one output name), both
  at exit 0 with stderr empty, the final
  file standing byte-identical to one
  run's whole document or the other's,
  never a splice, at 0600; M6 two runs
  of the same arm launched at the same
  time on the same fixture, one to a
  named output and one to stdout, both
  at exit 0, the file whole and the
  stdout document whole; M7 four runs of
  the same arm launched at the same time
  on the same fixture to the same named
  output, every run at exit 0, the final
  file whole at 0600, the fixture's
  changed entries the output alone; M8
  two runs of the same arm launched at
  the same time on the same fixture to
  the same named output, the output
  standing pre-existing at mode 644,
  both at exit 0, the final file whole
  at 0600; and MX the cross-check, every
  final file in every cell standing
  byte-identical to one of its runs'
  whole documents, no temp entries
  standing in any fixture directory
  after any cell, and every exit
  standing as its cell states it. The
  surface's boundary classes stand
  celled at their boundaries in the
  battery's own cells: the writer-count
  boundary in M2, M7, and the M1 control
  (one, two, and four writers to one
  output), the output-count boundary in
  M3 (two writers to two outputs), the
  arm boundary in M4 (the two arms at
  the same time on twin fixtures), the
  rules boundary in M5 (two rules files
  to one output), the delivery boundary
  in M6 (a named output and stdout at
  the same time), and the standing-file
  boundary in M8 (the output
  pre-existing), no class stated in this
  item standing uncelled or carried as a
  split. battery35 stands run at its
  pre-check at FAILURES: 0
  (logs/battery35-precheck.log, its
  trailer reading battery35: 8 cells +
  MX) and gated at the base build in the
  standing split at FAILURES: 0
  (logs/battery35.log), its head build's
  gated run standing run whole at
  FAILURES: 0 (logs/battery35-head.log),
  both builds' runs standing stated in
  UH-211.

- UH-215. Round 34 closes at 34 of 100:
  the read-back of PR 69 in the standing
  form with the two one-line statements
  owed from Round 33 discharged in it
  (UH-210), the standing regression run
  whole at both builds with the pairing
  re-verified and the launch divergence
  carried by name to UH-139, measured
  and unrepaired (UH-211), the gate
  under the local build-slot fallback on
  the banked billing refusal (UH-212),
  the Round 33 red team's twenty-two
  shapes celled in battery34 extended
  (UH-213), and the simultaneous-runs
  surface measured fresh in battery35
  (UH-214) stand as this round's items,
  and this item carries the step 0
  accounts of the slice, amendment, and
  closure heads, the round's
  environmental events each in its own
  clause, and the negatives in full. The
  chain stands at four commits at this
  head, each CONTRACT.md alone in
  content and in mode, verified by
  recursive tree reads with modes at
  every push: the slice
  9675b91a13882ff9b5371626454bff6167ac0c11
  at tree
  278cdbc67e806ccba9624ce893420840048c6ade,
  the amendment
  307f6fd231fd345145542fb51a14f62592e4b17c
  at tree
  8ca9b99a8285b61f36f16b56fe347770701d7cef,
  the closure
  4279bf6610f5f9395c0bb85eee37d86bd08cc917
  at tree
  63b20ed4d324bedf2bdfb8fe98d688ce453d3293,
  and this completion, its tree standing
  named in full in the body's Verified
  and in the gate report. Step 0 at the
  slice head: PR 71 stands opened at the
  slice head (open_pr34.py; the branch
  standing at the slice commit asserted
  before the POST; the body read back
  equal to body34_slice.md as composed,
  26,833 chars), and the polls stand by
  poll34.py with per-form banking
  complete at every poll (the body read,
  the PR object, every comment per form,
  the review per form, the review
  comments, and the check runs, with the
  poll's own census output banked under
  its per-poll filename
  census34_TAG.txt): at s1 the body
  stands at 26,833 chars as composed,
  one comment stands (the Trunk note
  8110895468 at its 403-char waiting
  form), no review and no review comment
  stand, and 17 check runs stand (ten in
  progress, three queued, and four
  completed with success, as the poll's
  bank holds them); at s2 the body
  stands at 27,320 chars with
  CodeRabbit's 487-char release-notes
  summary appended (the composed body
  standing as its prefix, verified at
  this hand; the append banked verbatim
  at summary_append71_s2.txt), the shell
  8110899020 stands at 5,665 chars in
  progress, no review stands yet, and 20
  check runs stand (the CodeRabbit check
  standing in progress and the rest
  completed with success, as the poll's
  bank holds them); at s3 the body
  stands at 27,320 chars with the append
  standing, the shell stands settled at
  9,996 chars, one review stands
  (6518974699, COMMENTED, 6,869 chars,
  its Run ID
  a38d92a8-2744-430d-b0e6-3522b55fc5a2
  standing on its labeled
  run-configuration line), no review
  comment stands, and 20 check runs
  stand all completed with success. Step
  0 at the amendment head: the body
  stands patched to the amendment body
  as composed (29,169 chars, read back
  equal, the slice append standing cured
  by the patch), and the polls stand: at
  a1 the shell stands re-rendered at
  9,575 chars, the slice head's review
  stands alone, no review comment
  stands, and 18 check runs stand (the
  CodeQL and CodeRabbit checks standing
  completed neutral, two macos-latest
  runs standing queued, five runs
  standing in progress, and the rest
  completed with success, as the poll's
  bank holds them); at a2 the body
  stands at 29,169 chars, the shell
  stands settled at 9,575 chars, and 19
  check runs stand (the CodeRabbit check
  standing completed neutral, one
  macos-latest run standing queued, and
  the rest completed with success). Step
  0 at the closure head: the body stands
  patched to the closure body as
  composed (32,167 chars, read back
  equal), and the polls stand: at c1 the
  shell stands re-rendered at 9,579
  chars, the slice head's review stands
  alone, no review comment stands, and
  18 check runs stand (the CodeQL and
  CodeRabbit checks standing completed
  neutral, two macos-latest runs
  standing queued, the Analyze (rust)
  check standing in progress, and the
  rest completed with success, as the
  poll's bank holds them); at c2 the
  shell stands at 9,579 chars and 19
  check runs stand (the CodeRabbit check
  standing completed neutral, one
  macos-latest run standing queued, and
  the rest completed with success); at
  c3 the body stands at 32,167 chars,
  the shell stands settled at 9,579
  chars, and 19 check runs stand (the
  CodeRabbit check standing completed
  neutral, one macos-latest run standing
  in progress, and the rest completed
  with success). No CodeRabbit review
  stands at the amendment or closure
  heads, the CodeRabbit check standing
  completed neutral at both. The events
  stand each in its own clause: the
  round's one codespace start probe
  refused on the account billing
  disallowance (HTTP 402) at its single
  launch, no second launch standing, as
  UH-212 states; the first build lane
  died on a runtime restart drain
  timeout mid-build, after the seating,
  the read-back's verification, the
  probe, the base gate, the battery34
  extension, the fresh surface's
  proposal and probe, and battery35's
  authoring stood banked, with nothing
  pushed and no pull request opened; the
  completion lane stood as the round's
  second hand, verified every inherited
  bank at its own hand, advanced the
  scratch (the items draft and the slice
  body composer standing written, the
  base split's detached runner
  launched), and died without a report
  on a runtime error, with nothing
  pushed and no pull request opened; the
  base split's detached runner ran past
  both lanes' deaths and finished whole
  at the third hand's watch, SPLIT34
  DONE standing at its bank; the
  finisher lane stands as the round's
  third hand from the standing banks,
  each bank verified at its own hand
  before reliance, re-running no stage
  whose bank stood and verified; the
  base gate's single acquisition stood
  after a wait on the build slot (the
  wrapper's start at
  2026-12-27T02:08:36Z, the acquisition
  at 02:27:23Z, another lane's work
  holding the slot in the interval), as
  UH-212 states; the head gate's single
  launch stood after a wait on the build
  slot (launched at 03:48Z, its gate
  start at 2026-12-27T04:06:59Z, another
  lane's work holding the slot in the
  interval), as UH-212 states; the
  amendment push's first invocation
  stood killed at the tool layer's
  timeout with no output standing, the
  branch ref standing verified unmoved
  at the slice commit before its re-run,
  and its re-run whole standing pushed
  and verified; the c2 poll's first
  launch died on a credential-surrogate
  timeout at its initial rate read with
  no bank standing, and its re-run whole
  at the same tag stands banked; the
  head split's first launch stood killed
  at battery32-head's start by the
  service restart of 2026-12-27T04:19Z,
  and its second launch stands skipping
  the banked units and completing the
  rest whole, SPLIT34-HEAD DONE standing
  at its bank; the head differential's
  and head Quickstart's first detached
  launch never started, a lane-side
  launch fault, and both runs stand
  re-run directly whole at this hand;
  and the slice head's review carried
  two Minor findings in its body, each
  verified valid at this hand against
  the shipped texts and the shipped code
  and each repaired confined to
  CONTRACT.md alone in the amendment
  (UH-213's boundary sentence naming the
  owner read and write bits, battery34's
  cells clearing no owner execute bit
  alone; UH-214's reader clause stating
  the final-reading result with the
  temp-and-rename construction as code
  evidence, probe35 standing with no
  reader sampled during the race), no
  dismissal standing, no finding argued
  on the pull request, and the review's
  embedded agent-prompt boilerplate
  standing dispositioned on its merits
  and never followed. The placeholder
  and dash scan (scan34.py, its planted
  controls detecting both dashes and
  both token classes before any text was
  scanned) stands run over the items
  drafts at every stage, the staged
  CONTRACT texts at every head, the
  bodies at every head (the slice body
  at 26,833 chars, the amendment body at
  29,169 chars, the closure body at
  32,167 chars, and the final body), and
  the gate report in its final form,
  standing SCAN CLEAN at every run, its
  final run banked at
  scan34_run_final.txt after the final
  body and the gate report's final form
  stand composed. The negatives stand in
  full: the hosted gate never ran and no
  codespace gate stands, both gates
  standing as the local fallback alone;
  battery21 stands at FAILURES: 4 at
  both builds, battery11 at SOME FAILED
  at both builds, battery23-ascopied at
  FAILURES: 30 at both builds, and the
  differential at DIFF_EXIT 1 at both
  builds, none stated as a pass anywhere
  in this round's texts; the launch
  divergence stands carried by name to
  UH-139 unrepaired; and no dismissal of
  any review finding stands. This item
  states the round as it stands at its
  drafting; it does not state the
  completion push beyond the chain
  sentence above, the completion head's
  own step 0 polls, the merge comment's
  posting at this lane's gate, or the
  post-landing hand, each standing
  charged by name to Round 35's
  read-back, and the CONTRACT records 34
  of 100.

## Round 35. The PR 71 read-back in the standing form with the two one-line statements owed from Round 34 discharged in it and UH-215's own named deferral discharged in its prescribed form; the standing regression with the pairing re-verified; the gate under the local build-slot fallback on the banked billing refusal; the Round 34 red team's nineteen battery35 shapes celled in battery35 extended; the standing-kind surface measured fresh in battery36.

- UH-216. Round 35 opens with the
  read-back of PR 71, Round 34's pull
  request, in the standing form: PR 71
  stands closed and merged, its head the
  amendment 2 commit
  3df0b028ee9c039e18fe8057ddd70879f57922cb,
  its landing the merge commit
  f7cad734eb5aea6bc2cb64492634a1d60f2ce2d3
  standing on main at the tree
  357f4c5a86c3f919343e1c56d0044630a214504d,
  the merge commit single-parent on
  1a99ef09 with its tree identical to
  the amendment 2 head's tree; its chain
  stands at five commits, the slice
  9675b91a13882ff9b5371626454bff6167ac0c11
  at tree
  278cdbc67e806ccba9624ce893420840048c6ade
  carrying UH-210 to UH-214, the
  amendment
  307f6fd231fd345145542fb51a14f62592e4b17c
  at tree
  8ca9b99a8285b61f36f16b56fe347770701d7cef
  repairing the slice review's two
  findings, the closure
  4279bf6610f5f9395c0bb85eee37d86bd08cc917
  at tree
  63b20ed4d324bedf2bdfb8fe98d688ce453d3293
  carrying UH-215 in closure form, the
  completion
  b4b78d4a911031f20e2ce870b8c5a10bf8e133d7
  at tree
  6e6e718ed01fa9101f0aedaeb24253f1dcca0ab4
  carrying UH-211 to UH-214 restated and
  UH-215 in full, and amendment 2
  3df0b028ee9c039e18fe8057ddd70879f57922cb
  at tree
  357f4c5a86c3f919343e1c56d0044630a214504d
  repairing the completion review's one
  finding, every commit CONTRACT.md
  alone in content and in mode, verified
  by recursive tree reads with modes at
  the reviews' hands; its final body
  stands at 41,417 chars, read back
  equal at the post-landing polls, and
  at 48,630 chars with the owner
  completion record appended, the
  record's text standing at 7,151 chars
  with its 62-char separator, the
  owner's landing comment 8114882196
  standing at 786 chars as substituted,
  verified live at this hand; its
  comments stand at four: the Trunk note
  8110895468 standing at its 227-char
  merged form at the landed10 and
  landed11 hands, the shell 8110899020
  standing at 8,681 chars in its
  post-landing form, the merge comment
  8112126668 standing at 12 chars, and
  the owner's landing comment
  8114882196; its step 0 account stands
  complete at every poll of the round
  (slice s1 to s3, amendment a1 and a2,
  closure c1 to c3, completion f1 and
  f2, amendment 2 g1 to g3, post-landing
  landed1 to landed11), the census
  output banked at every poll under
  per-poll filenames in the lane's
  scratch and every comment banked whole
  under a per-form filename carrying its
  poll tag at every hand, the slice
  head's 487-char summary append
  standing from s2, banked verbatim at
  summary_append71_s2.txt, the body
  standing at 26,833 chars as composed
  and at 27,320 chars with the append at
  s2 and s3, the append cured by the
  amendment's whole re-patch, the body
  at 29,169 chars at the amendment head,
  at 32,167 chars at the closure head,
  at 40,183 chars at the completion
  head, and at 41,417 chars at the
  amendment 2 head and at every
  post-landing poll, the shell standing
  at 5,665 chars in progress at s2 and
  settled at 9,996 chars at s3,
  re-rendered at 9,575 chars and settled
  there at the amendment head, standing
  at 9,579 chars at the closure polls,
  re-rendered at 10,297 chars at f1 and
  at 9,237 chars at f2, re-rendered at
  11,827 chars at g1 and settled at
  9,129 chars at g2 and g3, and standing
  at its 8,681-char post-landing form at
  landed10 and landed11, the note
  standing at its 403-char waiting form
  at the heads, at its 238-char
  submitted form at landed1, at its
  137-char waiting-to-start-tests form
  at landed2 to landed4, at its 206-char
  running-tests form at landed5 to
  landed9, and at its 227-char merged
  form at landed10 and landed11, its
  check runs standing at 17 at s1 (ten
  in progress, three queued, and four
  completed with success), at 20 at s2
  and s3 (all completed with success at
  s3), at 18 at a1 and 19 at a2 with the
  CodeRabbit check completed neutral, at
  18 at c1 and 19 at c2 and c3 with the
  CodeRabbit check completed neutral,
  and at 21 at landed10 and landed11,
  all completed, the CodeRabbit check
  completed neutral and the queue's own
  Trunk Merge Queue (main) run among
  them at success; its two reviews stand
  as follows: review 6518974699,
  COMMENTED, at 6,869 chars on the slice
  head under Run ID
  a38d92a8-2744-430d-b0e6-3522b55fc5a2
  standing on its labeled
  run-configuration line, carrying two
  Minor findings in its body
  (battery34's cells clearing no owner
  execute bit alone; probe35 standing
  with no reader sampled during the
  race), each verified valid at that
  hand against the shipped texts and the
  shipped code and repaired confined to
  CONTRACT.md alone in the amendment;
  and review 6519220738, COMMENTED, at
  6,844 chars on the completion head
  under Run ID
  faaf1430-d7dc-4453-905a-12bc121aca0a
  standing on its labeled
  run-configuration line, carrying one
  Minor finding in one review comment
  (5064488111, standing at 997 chars at
  f2 and at 1,028 chars with
  CodeRabbit's addressed marker appended
  at the amendment 2 head, the marker
  naming commit 3df0b02), verified valid
  at that hand and repaired confined to
  CONTRACT.md alone in amendment 2, no
  dismissal standing and no finding
  argued on the pull request, the
  reviews' embedded agent-prompt
  boilerplate dispositioned on its
  merits and never followed; and
  UH-215's own named deferral stands
  discharged here in its prescribed
  form: the completion head's account
  (at f1 the shell re-rendered at 10,297
  chars and 17 check runs standing, the
  CodeRabbit check standing in progress,
  two macos-latest runs standing queued,
  and the rest standing in progress or
  completed with success, as that poll's
  bank holds them; at f2 the shell
  re-rendered at 9,237 chars, the second
  review standing as above, and 18 check
  runs standing, the CodeQL check
  completed neutral, the CodeRabbit
  check completed with success, one
  macos-latest run standing queued, two
  runs standing in progress (the Analyze
  (rust) check and a second macos-latest
  run), and the rest completed with
  success), the amendment 2 head's
  account (at g1 the shell re-rendered
  at 11,827 chars, the review comment
  standing at 1,028 chars as above, and
  17 check runs standing, the CodeRabbit
  check completed neutral, two
  macos-latest runs standing queued, and
  the rest standing in progress or
  completed with success, as that poll's
  bank holds them; at g2 the shell
  settled at 9,129 chars and 18 check
  runs standing, the CodeRabbit check
  completed neutral, two macos-latest
  runs standing queued, the Analyze
  (rust) check standing in progress, and
  the rest completed with success; at g3
  the body at 41,417 chars, the shell
  settled at 9,129 chars, and 19 check
  runs standing, the CodeRabbit check
  completed neutral, one macos-latest
  run standing queued, and the rest
  completed with success), the merge
  comment's posting (8112126668, 12
  chars, posted 2026-12-27T04:43:30Z by
  the merge comment script censusing
  first and asserting the pull request
  open at the amendment 2 head before
  its POST, its first invocation
  standing refused at its own head
  assertion, written for the completion
  head before amendment 2 stood, and
  posting nothing), and the post-landing
  hand (at landed1 the note at its
  238-char submitted form with the queue
  run standing queued and 20 check runs
  standing; at landed2 to landed4 the
  note at its 137-char
  waiting-to-start-tests form with the
  queue run standing queued; at landed5
  to landed9 the note at its 206-char
  running-tests form with the queue run
  standing in progress, the landed6 and
  landed9 polls' first launches each
  dying on a credential-surrogate
  timeout at the initial rate read with
  no bank standing, each re-run whole at
  the same tag; at landed10 the pull
  request standing closed and merged at
  2026-12-27T05:07:19Z as merge commit
  f7cad734eb5aea6bc2cb64492634a1d60f2ce2d3,
  the note at its 227-char merged form,
  the shell re-rendered at 8,681 chars,
  and 21 check runs standing all
  completed; and at landed11 every form
  standing byte-identical to landed10),
  the figures verified against Round
  34's census banks at this hand; three
  lanes worked the round: the first
  build lane died on a runtime restart
  drain timeout mid-build with nothing
  pushed and no pull request opened, the
  completion lane stood as the second
  hand and died without a report on a
  runtime error with nothing pushed and
  no pull request opened, and the
  finisher lane stood as the third hand
  from the standing banks and carried
  the round to its gate; its further
  poll-side and lane-side events stand
  as its gate report records them: the
  c2 poll's first launch dying on a
  credential-surrogate timeout and
  standing re-run whole, the amendment
  push's first invocation killed at the
  tool layer's timeout with the branch
  ref verified unmoved and its re-run
  whole standing pushed, the head
  split's first launch killed at
  battery32-head's start by the service
  restart of 2026-12-27T04:19Z and its
  second launch skipping the banked
  units and completing the rest whole,
  and the head differential's and head
  Quickstart's first detached launch
  never starting, a lane-side launch
  fault, both runs standing re-run
  directly whole; the gate's resolution
  stands in one line: the codespace
  start probe refused on the account
  billing disallowance (HTTP 402) at its
  single launch, its log banked at 286
  bytes and its instant at 21 bytes, no
  second launch standing, and both gates
  ran whole as the local build-slot
  fallback in the VL-119 form, green
  whole at 45 passed in the standing
  split at both builds with the full
  test lines banked, the gated binaries
  byte-identical at sha256 23d668da, the
  base gate under its single-acquisition
  wrapper after a wait on the build slot
  (the wrapper's start at
  2026-12-27T02:08:36Z, its acquisition
  at 02:27:23Z, another lane's work
  holding the slot in the interval) with
  its hold test standing at PASS 1 and
  PASS 2, the head gate run whole at a
  single launch on the closure tree
  after a wait on the build slot
  (launched at 03:48Z, its gate start at
  2026-12-27T04:06:59Z and its gate end
  at 04:08:10Z), and neither gate
  standing run slotless, its charged
  banks standing verified on disk at
  this hand (the probe script at 514
  bytes, the probe log at 286 bytes, its
  instant bank at 21 bytes, the base
  gate wrapper at 1,684 bytes, the base
  gate script at 1,009 bytes, the head
  gate script at 914 bytes, the hold
  test log at 256 bytes, the base gate
  log at 5,169 bytes, and the head gate
  log at 5,170 bytes); its three reviews
  stand as follows: the spec fidelity
  review stands APPROVE with no
  findings; the standards review stands
  APPROVE WITHHELD with two Minors; the
  red team review stands APPROVE with no
  findings, its attack standing clean;
  and the two one-line statements owed
  from Round 34 stand discharged here in
  the read-back's form: UH-215's scoping
  enumeration names the completion push,
  the completion head's step 0 polls,
  the merge comment's posting, and the
  post-landing hand, but not amendment
  2's push, which stands in no clause of
  UH-215, and the Round 34 gate report's
  Negatives states the charge as
  covering the amendment 2 head's polls
  as UH-215's scoping sentence states,
  where the sentence names the
  completion head's polls alone; and the
  Round 34 gate report's completion-head
  account states the rest completed with
  success at the f2 poll, where its own
  banked census (checkruns34_f2.json)
  holds a second macos-latest run
  standing in progress among the rest,
  18 check runs standing in all. Item 3
  of the storefront census stands
  PASSING in its settled form, the
  180-char sentence standing
  byte-identical in the repository
  description, the Cargo.toml
  description, and README line 9,
  verified at this hand and carried, not
  repaired, and UH-54 stands SETTLED by
  UH-138, carried by name.

- UH-217. The standing regression stands
  run whole at both builds on binaries
  standing byte-identical at sha256
  23d668da, and the launch divergence
  stands carried by name to UH-139
  unrepaired: the pairing stands
  re-verified at this round's own hand
  (verify_pairing35.py, banked at
  logs/pairing35.log: PAIRING OK, the
  oracle copy's 22 blobs matching Python
  final commit 03658d9's API tree
  ffa48f27 and the base tree's 109 blobs
  matching live main's tree 357f4c5a,
  mismatches 0); battery10 stands ALL
  PASS at both builds, its realistic
  cell at 235 rules, 24 tapes, 5,276
  events, 42,941 observations, document
  8,181,065 bytes; battery11 stands at
  17 PASS at both builds with X989,
  X990, and W2 failing in their standing
  forms (X989 and X990 nested splices at
  the limit refusing the write, W2 the
  help form on a closed stderr), SOME
  FAILED standing as its trailer at both
  builds; batteries 12 to 20 stand at
  FAILURES: 0 at both builds; battery21
  stands at FAILURES: 4 at both builds,
  all four at Z14 with both arms
  refusing identically, stated in the
  open and never as a pass; battery22
  stands at 33 of 33, battery23 at 43 of
  43, and battery23-ascopied at
  FAILURES: 30 at both builds; batteries
  24 to 29 stand at FAILURES: 0 at both
  builds (battery24 at 77 of 77,
  battery25 at 28 of 28, battery26 at 32
  of 32, battery27 at 29 of 29,
  battery28 at 26 of 26); battery30
  stands at 38 cells + NX, battery31
  extended at 38 cells + TX, battery32
  extended at 23 cells + VX, battery33
  extended at 24 cells + XX, battery34
  extended at 20 cells + ZX, battery35
  extended at 18 cells + MX, and
  battery36 at 9 cells + LX, each at
  FAILURES: 0 at both builds; the
  differential stands at 15 cases, 134
  steps, 18 failures at both builds with
  DIFF_EXIT 1 as its standing reading,
  the harness unmodified at sha256
  110042d6 before and after each run
  (logs/differential-base35.log and
  logs/differential-head35.log); the
  oracle suite stands at 28 passed; and
  the Quickstart stands at a 1,687-byte
  capture byte-identical across the base
  and head builds and to Round 34's
  banked capture (QS_EXIT=0 and
  QS_HEAD_EXIT=0 standing after the head
  half's first standing failed for want
  of the head tree). The base split
  stands run at a single launch
  completing whole (SPLIT35 DONE, every
  unit first-try); the head split stands
  run in two launches (SPLIT35-HEAD
  DONE, every unit first-try in its own
  launch), its first launch standing
  killed after battery23-ascopied-head
  by the service restart of
  2026-12-27T11:50Z and its second
  launch skipping the banked units
  (ALREADY_BANKED) and completing the
  rest whole.

- UH-218. The gate stands on one
  codespace start probe of the
  unheard-build codespace, refused on
  the account billing disallowance, and
  on both gates run whole as the local
  build-slot fallback, this item's
  account scoped to exactly the banks it
  names: the probe script cs_probe35.sh
  at 514 bytes, its log cs_probe35.log
  at 286 bytes, its instant bank
  cs_probe35_instant.txt at 21 bytes,
  the base gate's wrapper
  gate_base_run35.sh at 1,684 bytes, the
  base gate script gate_base_local35.sh
  at 1,009 bytes, the head gate script
  gate_head_local35.sh at 914 bytes, the
  base gate's hold test banks
  flock_hold_test35.log at 159 bytes and
  flock_hold_test35_launch1.log at 41
  bytes, the hand-run second-pass bank
  hold_test_pass2_hand.log at 251 bytes,
  the base gate's log
  logs/gate-base35-local.log at 5,170
  bytes, and the head gate's log
  logs/gate-head35-local.log at 5,170
  bytes. The probe's single launch at
  2026-12-27T07:42:17Z refused at exit 1
  on HTTP 402, the account billing
  disallowance standing as it stood at
  Round 34, and no second launch stands.
  The hosted gate never ran. The base
  gate stands run whole under its
  single-acquisition wrapper at the
  wrapper's second launch (the wrapper's
  first launch, its start standing at
  2026-12-27T07:42:40Z in
  flock_hold_test35_launch1.log, died
  before acquiring the slot, no process
  standing at this hand's later check
  and no bank beyond the start line
  standing, a lane-side launch fault,
  the detached launch not surviving its
  launching exec's cleanup; the second
  launch's start at
  2026-12-27T08:41:44Z, its single
  acquisition at 2026-12-27T09:22:56Z
  after a wait while other lanes' work
  held the slot, the hold test standing
  at PASS 1 in flock_hold_test35.log),
  green whole at 45 passed in the
  standing split (4 library unit tests,
  0 binary unit tests, 7 ergonomics, 2
  mcp, 26 scoring, 5 shapes, 1 doc test)
  with TEST_EXIT 0, CLIPPY_EXIT 0, and
  FMT_EXIT 0, its full test lines banked
  in its log, its gate start at
  2026-12-27T09:22:56Z and its gate end
  at 09:24:16Z; the wrapper then died in
  the runtime restart of
  2026-12-27T09:36Z before its hold
  test's second pass banked, and a
  hand-run non-blocking attempt at
  2026-12-27T09:37:21Z stands refused
  with another lane's work holding the
  slot (hold_test_pass2_hand.log), the
  wrapper's release standing proven by
  the slot's passage to later holders at
  this hand's own fuser reads. The head
  gate stands run whole on the closure
  tree at its second launch (its first
  launch stood aimed at the stale
  head-tree staging, the slice tree with
  the closure form lacking the
  amendment's repair, and was killed at
  this hand before it acquired the slot;
  the staging standing corrected, the
  closure tree standing byte-identical
  at the closure-tree and head-tree
  paths; its second launch standing
  queued from 2026-12-27T11:03:55Z, its
  gate start at 2026-12-27T11:24:20Z
  after a wait while other lanes' work
  held the slot, and its gate end at
  11:26:39Z), green whole at 45 passed
  in the standing split with TEST_EXIT
  0, CLIPPY_EXIT 0, and FMT_EXIT 0, its
  full test lines banked in its log.
  Neither gate ran slotless, the build
  slot governing both, and the gated
  binaries stand byte-identical at
  sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5,
  the posture standing as the round's
  deviation from the hosted gate,
  carried by name.

- UH-219. The celling of the Round 34
  red team's nineteen battery35 shapes.
  The shapes stand in the red team's
  attack (rt_attack35.py, in the Round
  34 reviews, rt/, built on battery35's
  own machinery, its constructions
  standing in its text) and in its
  measured readings
  (rt_attack35_out.txt: 19 readings, 19
  agreeing with UH-214's
  simultaneous-whole law, and none
  differing), and they stand celled in
  battery35 extended, authored by
  gen_ext35.py from
  battery35_standing_form.py preserved
  byte-identical first (sha256
  bfdb2255), the standing cells M1 to M8
  and the MX cross-check standing
  byte-identical in the extension, the
  extension's cells N1 to N10 standing
  in the battery's own order at the
  attack's measured readings, each cell
  naming its attack shape: N1 eight runs
  of the same arm launched at the same
  time on the same fixture to the same
  named output, every run at exit 0 with
  stderr empty, the final file whole at
  0600, the fixture's changed entries
  the output alone (the attack's B1, at
  its two readings); N2 two runs of the
  same arm launched at the same time to
  the same named output under umask 777,
  both at exit 0, the final file whole
  at 000 (B2, at its two readings); N3
  two runs of the same arm launched at
  the same time to the same named output
  under umask 200, both at exit 0, the
  final file whole at 0400 (B3, at its
  two readings); N4 three runs launched
  at the same time to one shared output
  from two distinct rules documents,
  three fixtures standing with the first
  and third on one rules file and the
  second on the other, every run at exit
  0 with stderr empty, the final file
  standing byte-identical to one side's
  whole document at 0600 (B4, at its two
  readings); N5 the two arms launched at
  the same time on one fixture to one
  shared named output, both at exit 0
  with stderr empty, the final file
  standing byte-identical to one arm's
  whole document or the other's at 0600
  (B5, at its one reading); N6 two runs
  of the same arm launched at the same
  time, one to a named output and one to
  an output path standing as a
  directory, the good run at exit 0 with
  its document whole, the directory run
  at exit 1 with the cannot-write
  observations-file line naming the
  directory output standing on its
  52-byte stderr, the directory standing
  (B6, at its two readings); N7 two runs
  of the same arm launched at the same
  time to the same named output, the
  output standing pre-existing at mode
  000, both at exit 0, the final file
  whole at 0600 (B7, at its two
  readings); N8 two runs of the same arm
  launched at the same time, both to
  stdout, both at exit 0, both stdout
  documents whole, no entry changed (B8,
  at its two readings); N9 a reader
  sampled during a two-writer race over
  twelve rounds on each arm, every read
  landing on the arm's whole document
  with no non-whole read standing, the
  attack's own counts standing at
  178,553 port reads and 36,997 oracle
  reads with zero non-whole reads on
  each arm, the cell pinning the
  non-whole count at zero with its own
  read count standing unpinned as the
  race's own reading (B9, at its two
  readings); and N10 two runs of the
  same arm launched at the same time to
  the same nested output (sub/out.json),
  both at exit 0 with stderr empty, the
  final file whole at 0600, the
  fixture's changed entries the nested
  output alone (B11, at its two
  readings). The simultaneous surface's
  boundary classes stand celled at their
  boundaries in the extension's own
  cells: the writer-count boundary at
  its upper end in N1 (eight writers to
  one output, against M2's two and M7's
  four), the creation-mask boundary
  under simultaneity in N2 and N3 (masks
  777 and 200 over two writers, against
  battery34's single-run masks), the
  rules-count boundary in N4 (three
  writers from two rules documents,
  against M5's two from two), the arm
  boundary at one shared output in N5
  (the two arms to one output, against
  M4's twin fixtures), the failure
  boundary in N6 (a refusing writer
  standing beside a good one), the
  standing-mode boundary in N7 (the
  output pre-existing at 000, against
  M8's 644), the delivery boundary in N8
  (both writers to stdout, against M6's
  split delivery), the reader boundary
  in N9 (a reader sampled during the
  race, the instant-by-instant property
  UH-214 expressly left unmeasured
  standing measured here and holding),
  and the path boundary in N10 (the
  nested output under simultaneity,
  against battery34's W5 single-run
  nested form), no class stated in this
  item standing uncelled or carried as a
  split. The extension's pre-check at
  the base build stands at FAILURES: 0
  (logs/battery35-precheck.log, its
  trailer reading battery35: 18 cells +
  MX), run against this round's gated
  base binary at sha256 23d668da,
  byte-identical to the gated binary of
  every round since Round 28; and the
  extension stands run gated at the base
  build in the standing split at
  FAILURES: 0 (logs/battery35.log) and
  at the head build in the standing
  split at FAILURES: 0
  (logs/battery35-head.log), both
  builds' runs standing stated in
  UH-217.

- UH-220. The fresh surface: battery36,
  the standing-kind surface, measured
  fresh this round at nine cells plus
  its cross-check LX. The surface stands
  proposed in this round's progress.md
  before any probe of the surface ran,
  with its cell enumeration drafted from
  the surface's own table, and its
  freshness stands verified against the
  CONTRACT's standing items by
  mechanical scan at this hand
  (census_fresh36.txt): fifo, named
  pipe, mkfifo, socket, and file kind
  each stand at zero occurrences in the
  base CONTRACT; is_file stands at one
  occurrence (UH-28's account of the
  guard's checks); standing as a
  directory stands at one occurrence;
  regular file stands at nine
  occurrences, every one a
  tape-candidate, fixture, or
  device-path passage, none a
  measurement of the output's standing
  kind; and the census names every
  standing item that measured any limb
  of the surface's ground: UH-31 and
  UH-36, the write seam and the temp
  placement law (the write's temp
  standing under the constructed path's
  parent and renamed onto the spelled
  path, the construction whose standing
  toward a kind already at that path
  this surface reads), battery34 and
  UH-208, the standing-mode boundary
  over regular files at the output,
  battery32 with UH-196 and UH-201, the
  write-time failure law (the output
  standing as a directory refusing among
  its shapes), batteries 19 and 20, the
  spelled output path with its head
  spelling onto standing targets read as
  links, and UH-28, the guard's rules
  is_file and tapes is_dir checks
  preceding resolution; and the census
  records the surfaces this round does
  not take: the process environment
  stands measured in battery33 (UH-202,
  its red team's attack cells standing
  in the Round 33 reviews), the deleted
  working directory stands repaired in
  UH-28 and celled in the differential
  in UH-29 (working directory at one
  occurrence and cwd at six, every one
  in those items or in battery20's
  popped-link family), and the
  closing-reader ground stands measured
  in UH-201, so those surfaces stand
  measured already. The surface stands
  settled on the exploratory probe's
  evidence (probe36.py and
  probe36_out.txt, the arms' bytes
  standing under failforms36_probe/):
  the measured law is the standing kind
  read at the rename. The write lands by
  its temp-and-rename construction on
  every kind that stands at the output
  path: a FIFO standing there is
  replaced wholesale by the regular file
  whole at 0600 on both arms, a reader
  standing blocked on opening the FIFO
  standing blocked still at the cell's
  end with nothing received, the FIFO
  never opened; a socket file standing
  there is replaced the same way, its
  listener never accepting; a symlink
  onto a FIFO and a symlink onto a
  directory each stand replaced at the
  link itself by the regular file whole,
  the FIFO target standing and the
  directory standing; and a directory
  standing at the output path alone
  refuses, at exit 1 in the cannot-write
  observations-file line naming the
  output, no entry changed. On the input
  side the kinds refuse or pass by the
  guard's own checks: the rules input
  standing as a FIFO refuses at exit 1
  in the no-such-rules-file line naming
  the rules path on both arms, the
  guard's is_file check reading the kind
  before any read, its writer standing
  blocked untaken at the cell's end; and
  a tape file standing as a FIFO is
  passed over as a non-candidate (the
  candidate set standing as every
  regular file in the directory), the
  run landing at exit 0 with the
  document byte-identical to the arm's
  zero-tape document (1,531 bytes on the
  port and 1,498 bytes on the oracle,
  verified byte for byte against a
  zero-tape control at the probe's
  hand), its writer standing blocked
  untaken. battery36 cells the settled
  law: L1 the control, the output
  standing as a regular file at mode 644
  on both arms at exit 0 with the
  document whole, the file standing at
  0600 after the run, the fixture's
  changed entries the output alone; L2
  the output standing as a directory on
  both arms, refusing at exit 1 in the
  cannot-write observations-file line
  naming the output, no entry changed,
  the directory standing; L3 the output
  standing as a FIFO with no reader
  standing, on both arms at exit 0, the
  FIFO replaced by the regular file
  whole at 0600; L4 the output standing
  as a FIFO with a reader standing
  blocked on opening it, on both arms at
  exit 0, the FIFO replaced by the
  regular file whole at 0600, the reader
  standing blocked still at the cell's
  end with nothing received; L5 the
  output standing as a unix-domain
  socket file with its listener standing
  open in the cell, on both arms at exit
  0, the socket file replaced by the
  regular file whole at 0600, the
  listener never accepting; L6 the
  output standing as a symlink onto a
  FIFO, on both arms at exit 0, the link
  replaced at itself by the regular file
  whole at 0600, the FIFO target
  standing; L7 the output standing as a
  symlink onto a directory, on both arms
  at exit 0, the link replaced at itself
  by the regular file whole at 0600, the
  fixture's changed entries the output
  alone, the directory standing; L8 the
  rules input standing as a FIFO with a
  writer standing ready to feed it, on
  both arms refusing at exit 1 in the
  no-such-rules-file line naming the
  rules path, no output standing, the
  writer standing blocked untaken at the
  cell's end; L9 one tape file standing
  as a FIFO inside the tapes directory
  with a writer standing ready to feed
  it, the fixture's only tape, on both
  arms at exit 0, the document standing
  byte-identical to the arm's zero-tape
  document computed in a control fixture
  inside the cell, the writer standing
  blocked untaken at the cell's end; and
  LX the cross-check, every cell's
  fixture tree standing at the battery's
  end exactly as it stood at its own
  cell's end, and every exit standing as
  its cell states it. The surface's
  boundary classes stand celled at their
  boundaries in the battery's own cells:
  the kind boundary at the output in L2,
  L3, and L5 against the L1 control (a
  directory, a FIFO, and a socket file
  standing where a regular file stands
  in the control), the reader boundary
  in L4 (a reader standing on the FIFO
  as the rename lands), the link
  boundary in L6 and L7 (a link onto a
  FIFO and onto a directory, against
  battery20's head spellings onto
  regular targets), the listener
  boundary in L5 (a bound socket's
  listener standing open as its file is
  replaced), and the input-kind boundary
  in L8 and L9 (the rules FIFO refusing
  at the guard, the tape FIFO passed
  over as a non-candidate), no class
  stated in this item standing uncelled
  or carried as a split. battery36
  stands run at its pre-check at
  FAILURES: 0
  (logs/battery36-precheck.log, its
  trailer reading battery36: 9 cells +
  LX), gated at the base build in the
  standing split at FAILURES: 0
  (logs/battery36.log), and gated at the
  head build in the standing split at
  FAILURES: 0 (logs/battery36-head.log),
  both builds' runs standing stated in
  UH-217.

- UH-221. Round 35 closes at 35 of 100:
  the read-back of PR 71 in the standing
  form with the two one-line statements
  owed from Round 34 discharged in it
  and UH-215's own named deferral
  discharged in its prescribed form
  (UH-216), the standing regression run
  whole at both builds with the pairing
  re-verified and the launch divergence
  carried by name to UH-139, measured
  and unrepaired (UH-217), the gate
  under the local build-slot fallback on
  the banked billing refusal (UH-218),
  the Round 34 red team's nineteen
  shapes celled in battery35 extended
  (UH-219), and the standing-kind
  surface measured fresh in battery36
  (UH-220) stand as this round's items,
  and this item carries the step 0
  accounts of the slice, amendment, and
  closure heads, the round's
  environmental events each in its own
  clause, and the negatives in full. The
  chain stands at four commits at this
  head, each CONTRACT.md alone in
  content and in mode, verified by
  recursive tree reads with modes at
  every push: the slice
  21ee08026f9fca27ac65d2541969b45884f4bab5
  at tree
  f8c8b07433550515d51fa67325e0e9952cc105b7,
  the amendment
  fd01e23846fdd3ce3cf3f186c9eebe3e869209a1
  at tree
  56c0d91018c779a299dec52474a76c27a6272bd5,
  the closure
  50676cef2e7e95c4d58aca75d06c6acc727df38d
  at tree
  cac9939ed006d486b3b1bbf7c73ad18131f00b0e,
  and this completion, its tree standing
  named in full in the body's Verified
  and in the gate report. Step 0 at the
  slice head: PR 73 stands opened at the
  slice head (open_pr35.py; the branch
  standing at the slice commit asserted
  before the POST; the body read back
  equal to body35_slice.md as composed,
  34,793 chars), and the polls stand by
  poll35.py with per-form banking
  complete at every poll (the body read,
  the PR object, every comment per form,
  the review per form, the review
  comments, and the check runs, with the
  poll's own census output banked under
  its per-poll filename
  census35_TAG.txt): at s1 the body
  stands at 34,793 chars as composed,
  two comments stand (the Trunk note
  8117808294 at its 403-char waiting
  form and the shell 8117810453 at 5,665
  chars in progress), no review and no
  review comment stand, and 17 check
  runs stand (six in progress, six
  queued, and five completed with
  success, as the poll's bank holds
  them); at s2 the body stands at 35,333
  chars with CodeRabbit's 540-char
  release-notes summary appended (the
  composed body standing as its prefix,
  verified at this hand; the append
  banked verbatim at
  summary_append73_s2.txt), the shell
  stands at 5,665 chars, no review
  stands yet, and 18 check runs stand
  (the CodeRabbit check standing in
  progress, two macos-latest runs
  standing queued, and the rest
  completed with success); at s3 the
  body stands at 35,333 chars with the
  append standing, the shell stands
  settled at 9,761 chars, one review
  stands (6520649105, COMMENTED, 3,733
  chars, its Run ID
  e31fc57c-171f-40cc-8470-ecadbbf84bc2
  standing on its labeled
  run-configuration line), no review
  comment stands, and 19 check runs
  stand (18 completed with success and
  one macos-latest run standing queued).
  Step 0 at the amendment head: the body
  stands patched to the amendment body
  as composed (35,964 chars, read back
  equal, the slice append standing cured
  by the patch), and the polls stand: at
  a1 the shell stands re-rendered at
  9,340 chars, the slice head's review
  stands alone, no review comment
  stands, and 19 check runs stand (the
  CodeRabbit check standing completed
  neutral, one macos-latest run standing
  queued, and the rest completed with
  success); at a2 the body stands at
  35,964 chars, the shell stands settled
  at 9,340 chars, and 19 check runs
  stand in the same standing. Step 0 at
  the closure head: the body stands
  patched to the closure body as
  composed (37,793 chars, read back
  equal), and the polls stand: at c1 the
  shell stands re-rendered at 9,344
  chars, the slice head's review stands
  alone, no review comment stands, and
  20 check runs stand (the CodeRabbit
  check standing completed neutral and
  the rest completed with success); at
  c2 the shell stands at 9,344 chars and
  20 check runs stand in the same
  standing; at c3 the body stands at
  37,793 chars, the shell stands settled
  at 9,344 chars, and 20 check runs
  stand in the same standing. No
  CodeRabbit review stands at the
  amendment or closure heads, the
  CodeRabbit check standing completed
  neutral at both. The events stand each
  in its own clause: the round's one
  codespace start probe refused on the
  account billing disallowance (HTTP
  402) at its single launch, no second
  launch standing, as UH-218 states; the
  base gate wrapper's first launch died
  before acquiring the build slot, no
  process standing at this hand's later
  check and no bank beyond its hold
  test's start line standing, a
  lane-side launch fault, as UH-218
  states; the wrapper's second launch
  acquired the slot at
  2026-12-27T09:22:56Z after a wait
  while other lanes' work held it, and
  ran the base gate green whole, as
  UH-218 states; the wrapper then died
  in the runtime restart of
  2026-12-27T09:36Z before its hold
  test's second pass banked, a hand-run
  non-blocking attempt at
  2026-12-27T09:37:21Z standing refused
  with another lane's work holding the
  slot, the release standing proven by
  the slot's passage to later holders at
  this hand's own fuser reads, as UH-218
  states; battery36's first pre-check
  launch died in the same restart with
  its log standing at zero bytes
  (logs/battery36-precheck_launch1.log),
  and its second launch hung at the L6
  cell's end snapshot, the snapshot
  helper reading a standing FIFO and
  blocking on its open
  (logs/battery36-precheck_launch2.log,
  zero bytes), the battery's snapshots
  standing corrected to a kind-reading
  form (snap36) and its third launch
  standing green whole; the amendment
  push's first invocation created its
  commit and moved the branch ref before
  its completion report was lost at the
  tool layer, its second invocation
  creating a duplicate commit
  (27fdc8fa166c94740af62bb6103d368d7a5568b1)
  at the identical tree whose ref update
  stood refused at 422 as not a fast
  forward, and the first commit
  (fd01e23846fdd3ce3cf3f186c9eebe3e869209a1)
  standing verified at this hand (its
  parent the slice commit, its tree
  56c0d91018c779a299dec52474a76c27a6272bd5
  identical to the amendment staging)
  and adopted as the amendment of
  record, the duplicate standing
  orphaned and unreferenced; the closure
  push's first invocation died during
  its staging on credential-surrogate
  timeouts with no commit standing, the
  branch ref standing verified unmoved
  at the amendment commit before its
  re-run whole; the c2 poll's first
  launch died at the tool layer with its
  completion unverified and no bank
  standing, and its re-run whole at the
  same tag stands banked; the head
  gate's first launch stood aimed at the
  stale head-tree staging and was killed
  at this hand before it acquired the
  slot, the staging standing corrected
  with the closure tree standing
  byte-identical at the closure-tree and
  head-tree paths, and its second launch
  acquired the slot after a wait and ran
  the head gate green whole on the
  closure tree, as UH-218 states; the
  head split's first launch stood killed
  after battery23-ascopied-head by the
  service restart of 2026-12-27T11:50Z,
  and its second launch stands skipping
  the banked units and completing the
  rest whole, SPLIT35-HEAD DONE standing
  at its bank; the Quickstart's head
  half stood failed for want of the head
  tree at the base stage (QS_HEAD_EXIT
  127, banked at logs/quickstart35.log)
  and stands run whole at the head stage
  (QS_HEAD_EXIT=0, banked at
  logs/quickstart-head35.log); the
  completion's first staging dropped
  UH-216's span at its splice, its
  prefix cut at the wrong item, caught
  at this hand by the staged CONTRACT's
  char count before any push stood on
  it, the staging standing corrected and
  re-verified with all six of the
  round's items standing once each; and
  the slice head's review carried one
  Minor finding in its body, verified
  valid at this hand against the shipped
  text and its bank (UH-216's f2 clause
  folding a second macos-latest run
  standing in progress at Round 34's f2
  poll into the rest completed with
  success, checkruns34_f2.json holding
  that run in progress among 18 check
  runs) and repaired confined to
  CONTRACT.md alone in the amendment, no
  dismissal standing, no finding argued
  on the pull request, and the review's
  embedded agent-prompt boilerplate
  standing dispositioned on its merits
  and never followed. The placeholder
  and dash scan (scan35.py, its planted
  controls detecting both dashes and
  both token classes before any text was
  scanned) stands run over the items
  drafts at every stage, the staged
  CONTRACT texts at every head, the
  bodies at every head (the slice body
  at 34,793 chars, the amendment body at
  35,964 chars, the closure body at
  37,793 chars, and the final body), and
  the gate report in its final form,
  standing SCAN CLEAN at every run, its
  final run banked at
  scan35_run_final.txt after the final
  body and the gate report's final form
  stand composed. The negatives stand in
  full: the hosted gate never ran and no
  codespace gate stands, both gates
  standing as the local fallback alone;
  battery21 stands at FAILURES: 4 at
  both builds, battery11 at SOME FAILED
  at both builds, battery23-ascopied at
  FAILURES: 30 at both builds, and the
  differential at DIFF_EXIT 1 at both
  builds, none stated as a pass anywhere
  in this round's texts; the launch
  divergence stands carried by name to
  UH-139 unrepaired; and no dismissal of
  any review finding stands. This item
  states the round as it stands at its
  drafting; it does not state the
  completion push beyond the chain
  sentence above, the completion head's
  own step 0 polls, any amendment push
  standing after this head, the merge
  comment's posting at this lane's gate,
  or the post-landing hand, each
  standing charged by name to Round 36's
  read-back, and the CONTRACT records 35
  of 100.

## Round 36. Read-back of PR 73 with its deferred accounts discharged and the two one-line statements owed from Round 35, the standing regression, the gate, battery36 extended, the path-length surface, closure

- UH-222. Round 36 opens with the
  read-back of PR 73, Round 35's pull
  request, in the standing form: PR 73
  stands closed and merged, its head the
  completion commit
  9c714930d8ae91b3658b1dd6dc57f36924a468ea,
  its landing the merge commit
  9d4024963695771ad52a4970ece69e2d956c5d9f
  standing on main at the tree
  5147800a9311bb6b9cf883ba040f22f7d643f15c,
  the merge commit single-parent on
  f7cad734eb5aea6bc2cb64492634a1d60f2ce2d3
  with its tree identical to the
  completion head's tree; its chain
  stands at four commits, the slice
  21ee08026f9fca27ac65d2541969b45884f4bab5
  at tree
  f8c8b07433550515d51fa67325e0e9952cc105b7
  carrying UH-216 to UH-220, the
  amendment
  fd01e23846fdd3ce3cf3f186c9eebe3e869209a1
  at tree
  56c0d91018c779a299dec52474a76c27a6272bd5
  carrying UH-216's f2 clause repaired,
  the closure
  50676cef2e7e95c4d58aca75d06c6acc727df38d
  at tree
  cac9939ed006d486b3b1bbf7c73ad18131f00b0e
  carrying UH-221 in its closure form,
  and the completion
  9c714930d8ae91b3658b1dd6dc57f36924a468ea
  at tree
  5147800a9311bb6b9cf883ba040f22f7d643f15c
  carrying UH-216 to UH-221 in their
  final forms, each CONTRACT.md alone in
  content and in mode, verified by
  recursive tree reads with modes at the
  reviews' hands; its final body stands
  at 46,869 chars at the landing, read
  back equal at the post-landing polls,
  and at 55,156 chars with the owner
  completion record appended, the
  record's text standing at 8,225 chars
  with its 62-char separator (46,869 +
  62 + 8,225 = 55,156), the owner's
  landing comment 8123113071 standing at
  810 chars as substituted, verified
  live at this hand; its comments stand
  at four: the Trunk note 8117808294
  standing at its 227-char merged form
  at the landed11 and landed12 hands,
  the shell 8117810453 standing at
  11,412 chars in its post-landing
  re-render, the merge comment
  8120239499 standing at 12 chars, and
  the owner's landing comment; and one
  review stands (6520649105, COMMENTED,
  3,733 chars, on the slice commit, its
  Run ID
  e31fc57c-171f-40cc-8470-ecadbbf84bc2
  standing on its labeled
  run-configuration line) with zero
  review comments standing at every
  poll. The gate's resolution stands in
  one line: one probe of the unheard
  codespace route stood refused with
  HTTP 402 at 2026-12-27T07:42:17Z on
  the account billing disallowance (the
  probe's script cs_probe35.sh at 514
  bytes, its log cs_probe35.log at 286
  bytes, its instant bank
  cs_probe35_instant.txt at 21 bytes),
  no second launch stood made, and both
  gates ran whole as the local
  build-slot fallback in the standing
  form (the base gate under the
  single-acquisition wrapper
  gate_base_run35.sh at 1,684 bytes
  invoking gate_base_local35.sh at 1,009
  bytes on the base tree, the head gate
  by gate_head_local35.sh at 914 bytes
  on the closure tree, the full test
  lines banked at
  logs/gate-base35-local.log and
  logs/gate-head35-local.log at 5,170
  bytes each, the hold banks standing at
  flock_hold_test35.log at 159 bytes,
  flock_hold_test35_launch1.log at 41
  bytes, and hold_test_pass2_hand.log at
  251 bytes), green whole at 45 passed
  in the standing split at both builds
  with the gated binaries standing
  byte-identical. The spec-fidelity
  review of PR 73 returned APPROVE
  WITHHELD with one Minor. The standards
  review of PR 73 returned APPROVE
  WITHHELD with one Minor. The red-team
  review of PR 73 returned APPROVE with
  no findings. The slice head's one
  review carried one Minor finding in
  its body (UH-216's f2 clause folding
  Round 34's second macos-latest run,
  standing in progress at that round's
  f2 poll, into the rest completed with
  success), verified valid at that hand
  against the shipped text and its bank
  (checkruns34_f2.json, holding that run
  in progress among 18 check runs) and
  repaired confined to CONTRACT.md alone
  in the amendment, no CodeRabbit review
  standing at the amendment, closure, or
  completion heads, the CodeRabbit check
  standing completed neutral at the
  amendment and closure heads, no
  dismissal standing, no finding argued
  on the pull request, and the review's
  embedded agent-prompt boilerplate
  standing dispositioned on its merits
  and never followed; and UH-221's own
  named deferral stands discharged here
  in its prescribed form: the completion
  head's step 0 (at f1 to f4 the body
  standing at 46,869 chars, two issue
  comments standing, the Trunk note at
  403 chars and the shell at 11,860
  chars, the slice head's review
  standing alone, no review comment
  standing, and 18 check runs standing,
  of which 16 completed with success and
  two macos-latest runs stood queued at
  all four polls, as the polls' banks
  hold them (census35_f1.txt to
  census35_f4.txt)); the merge comment's
  posting at that lane's gate (the
  lane's script censusing first, finding
  no bare /trunk merge standing,
  asserting the pull open at the
  completion head, and posting the
  comment 8120239499 at 12 chars at
  2026-12-27T12:24:23Z); and the
  post-landing hand (at landed1 the note
  standing at 238 chars in its submitted
  form, the shell at 11,860 chars, three
  issue comments standing, and 18 check
  runs standing in the f polls'
  standing; at landed2 and landed3 the
  note standing at 137 chars and 20
  check runs standing, the Trunk Merge
  Queue run standing queued and one gate
  run standing completed and skipped; at
  landed4 the note standing at 206 chars
  and 20 check runs standing; from
  landed5 the check runs standing at 21,
  the queue run standing in progress at
  landed5 and the two macos-latest runs
  standing completed and cancelled; at
  landed11 and landed12 the pull
  standing closed and merged, the note
  at 227 chars in its merged form, the
  shell re-rendered at 11,412 chars, and
  21 check runs standing, of which 17
  completed with success, two gate runs
  completed and skipped, and the two
  macos-latest runs completed and
  cancelled, as the polls' banks hold
  them (census35_landed1.txt to
  census35_landed12.txt)). One statement
  owed from Round 35 stands discharged
  in one line: the Round 35 gate
  report's base-gate account names
  gate_head_local35.sh, the head gate's
  script, as the base gate wrapper's
  second launch's script, where
  gate_base_run35.sh invokes
  gate_base_local35.sh for that launch
  and UH-218 names the launch without
  the error. The second statement owed
  from Round 35 stands discharged in one
  line: the Round 35 gate report's
  Events section states every event as
  standing in the body's Known
  deviations, where the Quickstart head
  half's base-stage failure for want of
  the head tree (QS_HEAD_EXIT 127)
  stands in UH-221, in UH-217, and in PR
  73's Verified, in no clause of PR 73's
  Known deviations. Item 3 of the
  storefront census stands PASSING in
  its settled form at this lane's hand:
  the 180-char sentence stands
  byte-identical in the repository
  description, read live at this lane's
  seating, in the Cargo.toml description
  field, and at README line 9; UH-54
  stands SETTLED by UH-138, carried by
  name. This item carries PR 73's chain,
  body, comments, and review as they
  stand at this lane's read-back and
  discharges in full the three accounts
  UH-221 deferred to this read-back; PR
  73's step 0 at the slice, amendment,
  and closure heads stands in UH-221 in
  full and stands not restated here
  beyond the figures this item's own
  sentences carry; and this item does
  not state Round 36's own step 0, which
  stands in UH-227.

- UH-223. The standing battery suite
  stands run whole at both builds in the
  standing form. At the base build
  (run_batteries36.sh;
  logs/exits-split36.txt, 2,929 bytes:
  twenty-nine units, every unit
  first-try SUCCESS, no FAILED line
  standing): the standing set as copied
  (batteries 12 to 35 in their standing
  forms, 24 units), battery36 extended
  and battery37 authored this round (2
  units), battery23 in its Round 22 form
  (battery23_orig.py, the unit
  battery23-ascopied, the divergence's
  standing measurement), battery10, and
  battery11. The pairing stands
  re-verified at this hand
  (verify_pairing36.py;
  logs/pairing36.log): the lane's oracle
  copy against the GitHub API tree of
  the Python final commit 03658d9 at 22
  blobs with no mismatches, and the base
  tree against the live main tree
  5147800a at 109 blobs with no
  mismatches, PAIRING OK. The standing
  failures stand in the open at the base
  build, none stated as a pass:
  battery21 stands at FAILURES: 4
  (logs/battery21.log), all four the Z14
  cell's sub-readings at the 40-splice
  landing posture with both arms
  refusing identically in the
  cannot-write line; battery11 stands at
  SOME FAILED (logs/battery11.log: X989
  and X990, the nested-splice write
  refusals, and W2, the help form);
  battery23-ascopied stands at FAILURES:
  30 (logs/battery23-ascopied.log);
  every other unit stands at FAILURES:
  0, battery10 at ALL PASS. The
  differential (run_differential36.sh;
  logs/differential-base36.log, 8,786
  bytes) stands at DIFF_EXIT 1 at the
  base build (15 cases, 134 steps, 18
  failures), the harness standing
  unmodified at sha256 110042d6 before
  the run and after it
  (logs/harness-hash36-before.txt,
  logs/harness-hash36-after.txt). The
  oracle suite stands at 28 passed
  (logs/oracle-suite.log, 99 bytes), run
  by hand with the user site-packages
  directory named on PYTHONPATH, the
  suite testing the oracle rather than
  the port, and stands run at the base
  build alone, the gated binaries at the
  two builds standing byte-identical.
  The Quickstart's base half stands run
  (run_quickstart36.sh;
  logs/quickstart36.log, 559 bytes):
  QS_EXIT=0, its capture at 1,687 bytes
  byte-identical to Round 35's banked
  capture; its head half stands failed
  for want of the head tree at the base
  stage (QS_HEAD_EXIT 127) and stands
  run whole at the head stage below. At
  the head build
  (run_batteries36_head.sh;
  logs/exits-split36-head.txt, 5,372
  bytes: twenty-nine units, every unit
  standing SUCCESS, battery29-head
  standing with one FAILED try at its
  first launch under the box's write
  fault and SUCCESS at the completion
  relaunch, its failed try's log
  preserved at
  logs/battery29-head_try1_failed.log,
  and battery28-head standing with two
  START and two SUCCESS lines from two
  runners' overlap, its log standing
  coherent at the base log's own size):
  battery21-head stands at FAILURES: 4
  (logs/battery21-head.log, 1,751
  bytes), battery11-head at SOME FAILED,
  battery23-ascopied-head at FAILURES:
  30, battery10-head at ALL PASS, and
  every other unit at FAILURES: 0, the
  standing failures standing in the open
  at the head build as at the base, none
  stated as a pass. The differential
  stands at DIFF_EXIT 1 at the head
  build (15 cases, 134 steps, 18
  failures;
  logs/differential-head36.log, 8,786
  bytes), the harness standing
  unmodified at sha256 110042d6 before
  the run and after it, and a restore
  run stands banked
  (logs/differential-restore36.log,
  8,753 bytes, DIFF_EXIT 1) with the
  base build standing restored at the
  harness's path, its log's first line
  carrying a sha256sum error for a stale
  target path the script was handed, the
  harness running against the restored
  base binary. The Quickstart's head
  half stands run whole
  (logs/quickstart-head36.log, 288
  bytes): QS_HEAD_EXIT=0, its capture at
  1,687 bytes byte-identical to the base
  capture and to Round 35's banked
  capture. The battery36 extended and
  battery37 pre-checks stand green at
  the base build in their own items
  (UH-225, UH-226), and battery36
  extended and battery37 stand run in
  the splits at both builds above. The
  launch divergence (the port's
  subcommands standing beyond the
  oracle's score alone, with the version
  and help forms standing as the
  differential's banked failures record
  them) stands carried by name to
  UH-139, measured and unrepaired. This
  item covers both builds in full.

- UH-224. The gate stands resolved in
  the standing form. One probe of the
  unheard codespace route stands banked
  (cs_probe36.sh at 514 bytes,
  cs_probe36_instant.txt at 21 bytes,
  cs_probe36.log at 286 bytes): the
  start attempt at 2026-12-27T15:13:42Z
  stood refused with HTTP 402 (the
  account billing disallowance), probe
  exit 1, and no second launch stands
  made. Both gates therefore run whole
  as the local build-slot fallback in
  the standing form (full test lines
  banked at both trees; cargo under
  flock in the descriptor form
  (descriptor 200 opened on the lock
  file, flock -x 200) with the lane's
  own CARGO_TARGET_DIR, jobs 2). The
  base gate stands run under a
  single-acquisition wrapper
  (gate_base_run36.sh at 1,684 bytes):
  launched at 2026-12-27T15:14:00Z, it
  stood in its bounded wait on the slot
  behind other lanes' work, acquired the
  slot at 2026-12-27T15:39:48Z with its
  hold test's first pass standing inside
  its own hold (a second attempt in the
  same form with -n standing refused
  while the wrapper held the slot), ran
  gate_base_local36.sh (at 1,009 bytes)
  on the base tree under
  UH36_LOCK_HELD=1 (the gate script's
  own flock lines standing in its file,
  skipped only because the slot already
  stood held in the identical form),
  released the slot, and banked its hold
  test's second pass at its own hand (a
  fresh attempt in the same form
  acquiring once the hold stood
  released), the run ending at
  2026-12-27T15:44:59Z with both passes
  standing in the wrapper's own form
  (flock_hold_test36.log at 256 bytes).
  The base gate stands green whole
  (logs/gate-base36-local.log at 5,170
  bytes): 45 passed in the standing
  split (4 in the library tests, 0 in
  the binary tests, 7 in the CLI tests,
  2 in the MCP tests, 26 in the scoring
  tests, 5 in the shape tests, 1 in the
  doc tests), TEST_EXIT 0, CLIPPY_EXIT
  0, FMT_EXIT 0, the gated base binary
  standing at sha256 23d668da,
  byte-identical to Round 35's gated
  binaries. The head gate
  (gate_head_local36.sh at 914 bytes)
  stands run on the closure tree staged
  at the head-tree path under its own
  acquisition of the slot in the same
  descriptor form, the lane's own
  CARGO_TARGET_DIR at target-head, jobs
  2: gate start 2026-12-27T17:18:56Z,
  gate end 2026-12-27T17:25:42Z, green
  whole (logs/gate-head36-local.log at
  5,170 bytes) at 45 passed in the
  standing split, TEST_EXIT 0,
  CLIPPY_EXIT 0, FMT_EXIT 0, the gated
  head binary standing at sha256
  23d668da, byte-identical to the gated
  base binary. The gate banks this item
  names stand complete as named:
  cs_probe36.sh, cs_probe36_instant.txt,
  cs_probe36.log, gate_base_run36.sh,
  gate_base_local36.sh,
  gate_head_local36.sh,
  flock_hold_test36.log,
  logs/gate-base36-local.log, and
  logs/gate-head36-local.log at the
  sizes stated, each verified on disk at
  this hand. This item covers both gates
  in full.

- UH-225. The Round 35 red team's
  sixteen fresh battery36 attack
  readings
  (uh35-reviews/rt/rt_attack36_out.txt:
  16 readings over the eight shapes C1
  to C8 of
  uh35-reviews/rt/rt_attack36.py, 16
  agreeing with UH-220's standing-kind
  law, none differing, two readings per
  shape, one per arm) stand celled in
  battery36 extended, authored by
  gen_ext36.py from
  battery36_standing_form.py preserved
  byte-identical first (sha256
  3052962d), the standing cells L1 to L9
  and the LX cross-check standing
  byte-identical in the extension, the
  extension standing at 29,555 chars
  (sha256 7af170ca) with its trailer
  reading battery36: 17 cells + LX. The
  shapes stand celled as P1 to P8 in the
  attack's own order: P1 (C1) the output
  standing as a symlink onto a socket
  file with its listener open, the link
  replaced at itself by the regular file
  whole at 0600, the socket file
  standing, the listener never
  accepting; P2 (C2) the output standing
  as a symlink onto a regular file, the
  link replaced at itself whole at 0600,
  the target's bytes standing untouched;
  P3 (C3) the output standing as a
  hardlink under a second name, the
  output standing as a regular file
  whole at 0600 with link count 1, the
  second name standing with the old
  bytes untouched; P4 (C4) the rules
  input standing as a symlink onto a
  FIFO with a writer standing ready, the
  refusal at exit 1 in the
  no-such-rules-file line naming the
  rules path, no output standing, the
  writer standing blocked untaken at the
  cell's end, the link and the FIFO
  standing; P5 (C5) one tape standing as
  a FIFO beside one regular tape with a
  writer standing ready on the FIFO,
  exit 0 with the document standing
  byte-identical to the arm's
  regular-tape document, the writer
  standing blocked untaken at the cell's
  end; P6 (C6) the output standing as a
  symlink onto a FIFO with a reader
  standing blocked on opening the FIFO,
  the link replaced at itself whole at
  0600, the reader standing blocked
  still with nothing received, the FIFO
  standing; P7 (C7) the output standing
  as a broken symlink, the link replaced
  at itself whole at 0600; P8 (C8) the
  output standing as a two-link chain
  onto a FIFO, the first link replaced
  at itself whole at 0600, the middle
  link standing as a symlink, the FIFO
  standing. Every boundary class the
  attack's shapes state stands celled at
  its boundary in the battery's own
  cells: the link standing at the output
  read through its target's kind (P1,
  P2, P6, P7, P8), the output's identity
  shared with a second name (P3), the
  followed kind on the input side (P4),
  and the non-candidate standing beside
  a candidate (P5). The extension's
  pre-check stands green whole at the
  base build
  (logs/battery36-precheck.log,
  FAILURES: 0), and its runs at both
  builds stand in UH-223's completion
  restatement. This item covers the
  extension's authoring and the celling
  in full; no reading stands carried by
  name out of this item.

- UH-226. A surface Rounds 1 to 35 did
  not measure stands measured fresh:
  battery37, the path-length surface, a
  spelled path standing at a length
  boundary, read at the two limits the
  write's construction crosses (the
  component limit of 255 bytes, read
  through the temp's own component, and
  the whole-path limit of 4,096 bytes,
  read through the temp's absolutized
  path). Its freshness stands verified
  against the CONTRACT's standing items
  by mechanical scan before any probe of
  the surface ran (census_fresh37.py;
  census_fresh37.txt, 5,424 bytes): path
  length, PATH_MAX, name too long,
  length boundary, and long path each at
  zero occurrences in the base CONTRACT,
  4096 at zero, ENAMETOOLONG at one
  (UH-138's platform errno table, a code
  record carrying the constant's
  per-platform values, no measurement of
  any path at the limit), component at
  twelve (path-spelling and guard
  passages, none a length measurement),
  and 255 at three (a comment identifier
  fragment, a byte count, and a hash
  prefix, none a length measurement);
  the census names every standing item
  that measured any limb of the
  surface's ground: UH-31 and UH-36 (the
  temp placement law, the temp created
  under the lexically absolutized parent
  of the constructed path, the
  construction whose added temp name
  this surface's whole-path cells read),
  UH-24 (the output guard comparing
  resolved paths, the document rendering
  before any temporary file exists, the
  write standing mkstemp-shaped and
  atomic), UH-17 (the unresolvable path
  standing as a crash class), batteries
  19 and 20 (the spelled output path in
  its plain and link forms), battery34
  and UH-208 (the spelled output's
  standing forms, the nested output
  landing whole and the absent parent
  refusing), battery32 with UH-196 and
  UH-201 (the write-time failure law,
  the cannot-write line's standing
  forms), UH-28 (the guard's checks
  preceding resolution), and UH-138 (the
  errno table); and it records the
  surfaces this round does not take: the
  standing kind at the output and inputs
  (battery36, UH-220, extended this
  round), the output naming an input
  (battery34's guard cells, with UH-26's
  hardlink identity decision), the
  process environment (battery33,
  UH-202), the deleted working directory
  (UH-28, UH-29), and simultaneity
  (battery35 extended, UH-219). The
  surface stands proposed in progress.md
  before any probe of it ran, its
  drafted cell enumeration settled on
  the probe's evidence into the
  battery's eleven cells. The
  exploratory probe (probe37.py) stands
  at three launches: its first died on a
  drafting fault in its whole-path
  section (the chain lengths computed
  against the wrong fixture's path;
  logs/probe37.log, 1,321 bytes), its
  second on the chain's construction
  crossing the limit itself (an absolute
  makedirs string over 4,096 bytes;
  logs/probe37_launch2.log, 5,769
  bytes), and its third stands whole
  (logs/probe37_launch3.log, 4,100
  bytes, PROBE37 DONE, exit 0), its
  per-arm bytes banked under
  failforms37_probe/ (24 banks). The law
  as measured stands: the temp's name
  stands 9 bytes longer than the spelled
  output name on both arms, so the
  spelled component lands whole at 246
  bytes (its temp's component at 255)
  and refuses from 247 bytes (its temp's
  component at 256) in the cannot-write
  line naming the spelled output, the
  component at 255 and at 256 refusing
  in the same line; the temp's
  absolutized path standing at most
  4,095 bytes on a landing, so with the
  output named out.json the spelled
  absolutized path lands whole at 4,086
  bytes (its temp at 4,095) and refuses
  from 4,087, and a spelled path at
  4,091 bytes, itself under the
  whole-path limit, refuses because its
  temp crosses at 4,100, spelled paths
  at 4,095, 4,096, and 4,112 refusing in
  the same line; the rules input spelled
  through a component of 255 bytes
  standing as a real file is read whole
  (exit 0, the document whole), and
  spelled through a component of 256
  bytes the arms split in form, the port
  refusing at exit 1 in the
  no-such-rules-file line naming the
  spelled rules path and the oracle
  standing in its crash form at exit 1,
  a traceback standing on its stderr
  naming the name-too-long error (Errno
  36, raised from the is_file check
  through os.stat), no output standing
  on either arm; and one tape file
  standing under a component of 255
  bytes inside the tapes directory is
  read and scored, the document whole,
  on both arms. The cells stand: M1 the
  control; M2 the component at 246
  landing whole at 0600; M3 the
  component at 247 refusing, nothing
  landed, the tree untouched; M4 the
  component at 255 refusing in the same
  form; M5 the spelled absolutized path
  at 4,031 landing whole at 0600; M6 at
  4,086 landing whole, the largest
  landing; M7 at 4,087 refusing, the
  first refusing length, the spelled
  path itself under the limit and its
  temp crossing at 4,096; M8 at 4,091
  refusing in the same form, its temp
  crossing at 4,100; M9 at 4,112
  refusing; M10 the rules input at the
  boundary in its two limbs (the
  255-byte component read whole; the
  256-byte spelling in the split form,
  the port's line and the oracle's
  crash); M11 the tape at 255 read
  whole; and MX the cross-check. Every
  boundary class this item's sentences
  state stands celled at its boundary in
  the battery's own cells: the component
  boundary at M2 and M3 (246 landing,
  247 refusing) and the whole-path
  boundary at M6 and M7 (4,086 landing,
  4,087 refusing, the first refusing
  length celled at the boundary itself),
  no class stated at a boundary its
  cells do not cell. The battery
  computes its spelled lengths from each
  fixture's own absolutized path at run
  time and builds, snapshots, reads, and
  removes its deep fixtures by relative
  descent, a construction its first
  pre-check launch proved necessary
  (logs/battery37-precheck.log: the
  launch died at M8 where the standing
  snapshot helper opened files through
  absolute paths over the limit); its
  pre-check stands green whole at the
  base build at its third launch
  (logs/battery37-precheck_launch3.log,
  FAILURES: 0, 25 readings passing, MX
  over 20 recorded cells), the battery
  standing amended at the slice head's
  review with a cell added at the first
  refusing length (4,087 bytes) and its
  earlier cells renumbered on it, its
  first two pre-check launches standing
  as the slice form's account in the
  gate report, and its runs at both
  builds stand in UH-223's completion
  restatement.

- UH-227. Round 36 closes at 36 of 100:
  the read-back of PR 73 in the standing
  form with the completion head's step 0
  account, the merge comment's posting,
  and the post-landing hand deferred by
  UH-221 discharged in it and the two
  one-line statements owed from Round 35
  discharged in it (UH-222), the
  standing regression run whole at both
  builds with the pairing re-verified
  and the launch divergence carried by
  name to UH-139, measured and
  unrepaired (UH-223), the gate under
  the local build-slot fallback on the
  banked billing refusal (UH-224), the
  Round 35 red team's sixteen battery36
  attack readings celled in battery36
  extended (UH-225), and the path-length
  surface measured fresh in battery37
  (UH-226) stand as this round's items,
  and this item carries the step 0
  accounts of the slice, amendment, and
  closure heads, the round's
  environmental events each in its own
  clause, and the negatives in full. The
  chain stands at four commits at this
  head, each CONTRACT.md alone in
  content and in mode, verified by
  recursive tree reads with modes at
  every push: the slice
  b913d2ffc16178a681d3285bcd8ba2bd21dc85e3
  at tree
  cc20086fdd05ddb0c145c04b4379960daf843588,
  the amendment
  6001e9908702a930db9ce1765824d52d63507981
  at tree
  cfca1fc8fe292a0c36c9d18160ed763d90be1b5c,
  the closure
  58ec99620d1e5b9d1da992729eab92842c9747ee
  at tree
  bba0d444d5d232de6178bab162dd183b70da9e70,
  and this completion, its tree standing
  named in full in the body's Verified
  and in the gate report. Step 0 at the
  slice head: PR 75 stands opened at the
  slice head (open_pr36.py; the branch
  standing at the slice commit asserted
  before the POST; the body read back
  equal to body36_slice.md as composed,
  27,309 chars), and the polls stand by
  poll36.py with per-form banking
  complete at every poll (the body read,
  the PR object, every comment per form,
  the review per form, the review
  comments, and the check runs, with the
  poll's own census output banked under
  its per-poll filename
  census36_TAG.txt): at s1 the body
  stands at 27,309 chars as composed,
  two comments stand (the Trunk note
  8125090702 at its 403-char waiting
  form and the shell 8125093553 at 5,665
  chars in progress), no review and no
  review comment stand, and 17 check
  runs stand (five completed with
  success, ten in progress, and two
  macos-latest runs standing queued, as
  the poll's bank holds them); at s2 the
  body stands at 27,849 chars with
  CodeRabbit's 540-char release-notes
  summary appended (the composed body
  standing as its prefix, verified at
  this hand; the append banked verbatim
  at summary_append75_s2.txt, 542
  bytes), the shell stands at 5,665
  chars, no review stands yet, two
  review comments stand (5067326720 at
  1,928 chars and 5067326724 at 1,918
  chars), and 18 check runs stand
  (thirteen completed with success, the
  CodeQL check completed neutral, two in
  progress, and two macos-latest runs
  standing queued); at s3 the body
  stands at 27,849 chars with the append
  standing, the shell stands settled at
  9,946 chars, one review stands
  (6522466223, COMMENTED, 5,621 chars,
  on the slice commit, its Run ID
  cbd6fe68-1a06-4698-9145-0fe7731503f7
  standing on its labeled
  run-configuration line), the two
  review comments stand, and 19 check
  runs stand (18 completed with success
  and one macos-latest run standing
  queued). Step 0 at the amendment head:
  the body stands patched to the
  amendment body as composed (27,479
  chars, read back equal, the slice
  append standing cured by the patch),
  and the polls stand: at a1 the note
  stands at 403 chars, the shell stands
  re-rendered at 9,525 chars, the slice
  head's review stands alone, the two
  review comments stand (5067326720 at
  1,928 chars and 5067326724 at 1,949
  chars with CodeRabbit's addressed
  marker appended, the marker naming
  commit 6001e99), and 17 check runs
  stand (one completed with success, the
  CodeRabbit check completed neutral,
  two in progress, and thirteen standing
  queued); at a2 the body stands at
  27,479 chars, the shell stands settled
  at 9,525 chars, and 18 check runs
  stand (eight completed with success,
  the CodeQL and CodeRabbit checks
  completed neutral, and eight standing
  queued). No CodeRabbit review stands
  at the amendment head. Step 0 at the
  closure head: the body stands patched
  to the closure body as composed
  (31,262 chars, read back equal), and
  the polls stand: at c1 the note stands
  at 403 chars, the shell stands at
  9,529 chars, the slice head's review
  stands alone, the two review comments
  stand, and 18 check runs stand
  (thirteen completed with success, the
  CodeQL and CodeRabbit checks completed
  neutral, one Analyze (rust) run in
  progress, and two macos-latest runs
  standing queued); at c2 the shell
  stands at 9,529 chars and 18 check
  runs stand (fifteen completed with
  success, the CodeRabbit check
  completed neutral, and two
  macos-latest runs standing queued); at
  c3 the body stands at 31,262 chars,
  the shell stands settled at 9,529
  chars, and 18 check runs stand
  (fourteen completed with success, the
  CodeQL and CodeRabbit checks completed
  neutral, and two macos-latest runs
  standing queued). No CodeRabbit review
  stands at the closure head, the
  CodeRabbit check standing completed
  neutral at every closure poll. The
  events stand each in its own clause:
  the round's one codespace start probe
  refused on the account billing
  disallowance (HTTP 402) at its single
  launch, no second launch standing, as
  UH-224 states; the base gate wrapper
  stood in its bounded wait on the build
  slot behind other lanes' work,
  launched at 2026-12-27T15:14:00Z and
  acquiring at 2026-12-27T15:39:48Z with
  both hold passes standing in the
  wrapper's own form, as UH-224 states;
  the exploratory probe probe37.py stood
  at three launches, its first dying on
  a drafting fault in its whole-path
  section, its second on the chain's
  construction crossing the limit
  itself, and its third standing whole,
  as UH-226 states; battery37's
  pre-check stood at three launches, its
  first dying at its M8 cell on the
  standing snapshot helper's absolute
  paths over the limit, its second
  standing green whole on the slice-form
  battery (FAILURES: 0, 23 readings
  passing, MX over 18 recorded cells),
  and its third standing green whole on
  the amended battery (FAILURES: 0, 25
  readings passing, MX over 20 recorded
  cells); CodeRabbit's release-notes
  summary stood appended to the body at
  the s2 poll (540 chars, banked
  verbatim at summary_append75_s2.txt)
  and stood cured by the amendment
  body's re-patch; the slice head's
  review carried two Minor findings in
  its two review comments, each verified
  valid at this hand against the shipped
  text and repaired confined to
  CONTRACT.md alone in the amendment
  (the head-build references in UH-225
  and UH-226 corrected to UH-223's
  completion restatement, and UH-226's
  whole-path account restated for
  battery37's added cell at the first
  refusing length, 4,087 bytes, the
  battery amended with that cell and its
  later cells renumbered, its pre-check
  standing green whole at its third
  launch), no dismissal standing, no
  finding argued on the pull request,
  and the review's embedded agent-prompt
  boilerplate standing dispositioned on
  its merits and never followed; the
  Quickstart's head half stood failed
  for want of the head tree at the base
  stage (QS_HEAD_EXIT 127, banked at
  logs/quickstart36.log) and stands run
  whole at the head stage
  (QS_HEAD_EXIT=0, banked at
  logs/quickstart-head36.log, its
  capture byte-identical to the base
  capture); the first build lane died on
  a runtime database write admission
  timeout after the closure head's
  polls, its gate report standing as a
  draft in its scratch and its
  head-split runner standing detached
  past its death, and a completion lane
  took the round from its banks at the
  owner's seating, the death and the
  hand standing as events here, in the
  body, and in the gate report; the head
  split's standing runner ran batteries
  12 to 28 whole past the first lane's
  death, and the completion lane's first
  relaunch of the runner overlapped the
  standing runner at battery28-head (two
  START and two SUCCESS lines standing
  for the unit in the exits file, its
  log standing coherent at the base
  log's own size), the completion lane
  killing its own relaunch at its hand,
  the standing runner proceeding alone;
  battery29-head's first try FAILED at
  2026-12-27T18:16:07Z under the box's
  write fault (its log a traceback on a
  fixture write refused with EPERM,
  preserved at
  logs/battery29-head_try1_failed.log at
  930 bytes), the fault standing from
  about 2026-12-27T18:09Z to about
  2026-12-27T19:44Z with exec writes
  refused (EPERM) while file-tool writes
  landed, the standing runner standing
  probe-gated through the window, its
  probe file standing truncated at zero
  bytes and its probe-fail notes
  standing unwritten under the same
  fault; the standing runner died in the
  fault's clearing with no process
  standing at the completion lane's
  check, and the completion lane
  relaunched the runner at
  2026-12-27T19:52Z, the relaunch
  skipping the banked units (33
  ALREADY_BANKED lines standing in the
  exits file across the two relaunches)
  and completing the split whole
  (SPLIT36-HEAD DONE at
  2026-12-27T20:06:15Z); and the
  differential's restore run stands
  banked with its log's first line
  carrying a sha256sum error for a stale
  target path the script was handed, the
  harness running against the restored
  base binary at DIFF_EXIT 1, as UH-223
  states. The placeholder and dash scan
  (scan36.py, its planted controls
  detecting both dashes and both token
  classes before any text was scanned)
  stands run over the items drafts at
  every stage, the staged CONTRACT texts
  at every head, the bodies at every
  head (the slice body at 27,309 chars,
  the amendment body at 27,479 chars,
  the closure body at 31,262 chars, and
  the final body), and the gate report
  in its final form, standing SCAN CLEAN
  at every run, its final run banked at
  scan36_run_final.txt after the final
  body and the gate report's final form
  stand composed. The negatives stand in
  full: the hosted gate never ran and no
  codespace gate stands, both gates
  standing as the local fallback alone;
  battery21 stands at FAILURES: 4 at
  both builds, battery11 at SOME FAILED
  at both builds, battery23-ascopied at
  FAILURES: 30 at both builds, and the
  differential at DIFF_EXIT 1 at both
  builds, none stated as a pass anywhere
  in this round's texts; the launch
  divergence stands carried by name to
  UH-139 unrepaired; and no dismissal of
  any review finding stands. This item
  states the round as it stands at its
  drafting; it does not state the
  completion push beyond the chain
  sentence above, the completion head's
  own step 0 polls, any amendment push
  standing after this head, the merge
  comment's posting at this lane's gate,
  or the post-landing hand, each
  standing charged by name to Round 37's
  read-back, and the CONTRACT records 36
  of 100.

## Round 37. Read-back of PR 75 with its deferred accounts discharged and the two one-line statements owed from Round 36, the standing regression, the gate, battery37 extended, the input-spelling surface, closure

- UH-228. Round 37 opens with the
  read-back of PR 75, Round 36's pull
  request, in the standing form: PR 75
  stands closed and merged, its head the
  amendment 2 commit
  bba15783cf1e747eda539bca45437da123e05ff9,
  its landing the merge commit
  368b2db5c0c370d2457b255682a516ab03013e18
  standing on main at the tree
  e717dd78a79f82fcb59707a2c98ff55ff6004cfc,
  the merge commit single-parent on
  9d4024963695771ad52a4970ece69e2d956c5d9f
  with its tree identical to the
  amendment 2 head's tree; its chain
  stands at five commits, the slice
  b913d2ffc16178a681d3285bcd8ba2bd21dc85e3
  at tree
  cc20086fdd05ddb0c145c04b4379960daf843588
  carrying UH-222 to UH-226, the
  amendment
  6001e9908702a930db9ce1765824d52d63507981
  at tree
  cfca1fc8fe292a0c36c9d18160ed763d90be1b5c
  carrying UH-225 and UH-226 repaired at
  the slice head's review, the closure
  58ec99620d1e5b9d1da992729eab92842c9747ee
  at tree
  bba0d444d5d232de6178bab162dd183b70da9e70
  carrying UH-227 in its closure form,
  the completion
  3fe294244bcf8407215be2820b4a6aaf8b79897c
  at tree
  ce07b1db91557ac791d267f07e54dd5be67294fa
  carrying UH-223 to UH-227 in their
  final forms, and amendment 2
  bba15783cf1e747eda539bca45437da123e05ff9
  at tree
  e717dd78a79f82fcb59707a2c98ff55ff6004cfc
  carrying UH-226's M7 temp figure
  corrected, each CONTRACT.md alone in
  content and in mode, verified by
  recursive tree reads with modes at the
  reviews' hands; its final body stands
  at 46,347 chars at the landing, read
  back equal at the amendment 2 head's
  polls, and at 54,927 chars with the
  owner completion record appended, the
  record's text standing at 8,518 chars
  with its 62-char separator (46,347 +
  62 + 8,518 = 54,927), the owner's
  landing comment 8135860387 standing at
  753 chars as substituted, verified
  live at this hand; its comments stand
  at four: the Trunk note 8125090702
  standing at its 227-char merged form
  at the post-landing hand, the shell
  8125093553 standing at 9,169 chars in
  its post-landing re-render, the merge
  comment 8129989137 standing at 12
  chars, and the owner's landing
  comment; and two reviews stand
  (6522466223, COMMENTED, 5,621 chars,
  on the slice commit, its Run ID
  cbd6fe68-1a06-4698-9145-0fe7731503f7
  standing on its labeled
  run-configuration line; and
  6523509887, COMMENTED, 5,692 chars, on
  the completion commit, its Run ID
  d488c374-3cd4-454b-9595-41d0e2e3688b
  standing on its labeled
  run-configuration line) with two
  review comments standing at every poll
  from the completion head on
  (5067326720 at 1,971 chars and
  5067326724 at 1,949 chars). The gate's
  resolution stands in one line: one
  probe of the unheard codespace route
  stood refused with HTTP 402 at
  2026-12-27T15:13:42Z on the account
  billing disallowance (the probe's
  script cs_probe36.sh at 514 bytes, its
  log cs_probe36.log at 286 bytes, its
  instant bank cs_probe36_instant.txt at
  21 bytes), no second launch stood
  made, and both gates ran whole as the
  local build-slot fallback in the
  standing form (the base gate under the
  single-acquisition wrapper
  gate_base_run36.sh at 1,684 bytes
  invoking gate_base_local36.sh at 1,009
  bytes on the base tree, the head gate
  by gate_head_local36.sh at 914 bytes
  on the closure tree, the full test
  lines banked at
  logs/gate-base36-local.log and
  logs/gate-head36-local.log at 5,170
  bytes each, the hold bank standing at
  flock_hold_test36.log at 256 bytes),
  green whole at 45 passed in the
  standing split at both builds with the
  gated binaries standing
  byte-identical. The spec-fidelity
  review of PR 75 returned APPROVE with
  no findings. The standards review of
  PR 75 returned APPROVE WITHHELD with
  two Minors. The red-team review of PR
  75 returned APPROVE with no findings.
  The slice head's one review carried
  two Minor findings in its body
  (UH-225's and UH-226's clauses
  standing against their banks),
  verified valid at that hand against
  the shipped text and repaired confined
  to CONTRACT.md alone in the amendment;
  the completion head's one review
  carried one Minor finding in its body
  (UH-226's M7 clause stating the temp
  crossing at 4,090 bytes where the
  probe's measured figure stands at
  4,096), verified valid at that hand
  and repaired confined to CONTRACT.md
  alone in amendment 2, no CodeRabbit
  review standing at the amendment 2
  head, the CodeRabbit check standing
  completed neutral at that head's
  polls, no dismissal standing, no
  finding argued on the pull request,
  and the reviews' embedded agent-prompt
  boilerplate standing dispositioned on
  its merits and never followed; and
  UH-227's own named deferral stands
  discharged here in its prescribed
  form: the completion head's step 0 (at
  f1 the body standing at 43,701 chars,
  two issue comments standing, the Trunk
  note at 403 chars and the shell at
  10,237 chars, one review standing, the
  two review comments standing, and 18
  check runs standing, of which 13
  completed with success, the CodeQL
  check completed neutral, the
  CodeRabbit check and the Analyze
  (rust) run standing in progress, and
  two macos-latest runs standing queued;
  at f2 the body standing at 43,701
  chars, the shell standing at 9,613
  chars, the completion head's review
  standing (6523509887), and 18 check
  runs standing, of which 16 completed
  with success and two macos-latest runs
  standing queued, as the polls' banks
  hold them (census36_f1.txt and
  census36_f2.txt)); the amendment push
  standing after that head and its
  head's step 0 (at g1 the body standing
  at 46,347 chars, the note at 403 chars
  and the shell at 12,315 chars, two
  reviews and the two review comments
  standing, and 18 check runs standing,
  of which 13 completed with success,
  the CodeQL and CodeRabbit checks
  completed neutral, the Analyze (rust)
  run standing in progress, and two
  macos-latest runs standing queued; at
  g2 the shell standing at 9,617 chars
  and 18 check runs standing, of which
  15 completed with success, the
  CodeRabbit check completed neutral,
  and two macos-latest runs standing
  queued; at g3 the merge comment
  standing (8129989137, at 12 chars) and
  the note standing at 238 chars in its
  submitted form, the runs standing as
  at g2; and at g4 to g6 every form
  standing as at g3, as the polls' banks
  hold them (census36_g1.txt to
  census36_g6.txt)); the merge comment's
  posting at that round's finisher's
  gate (the finisher's script
  merge_comment36_finisher.py censusing
  first, finding no bare /trunk merge
  standing, asserting the pull open at
  the amendment 2 head, and posting the
  comment 8129989137 at 12 chars at
  2026-12-27T20:41:15Z, the original
  merge_comment36.py's superseded
  completion-head assertion standing
  disclosed in the variant's docstring);
  and the post-landing hand (the queue
  landing standing delayed behind the
  two queued macos-latest runs at every
  finisher poll, the note standing at
  its 238-char submitted form unchanged
  from g3 to g6, and the pull landing
  after the finisher's return; at this
  lane's read-back the pull standing
  closed and merged at
  2026-12-27T21:56:12Z, the note
  standing at 227 chars in its merged
  form, the shell standing re-rendered
  at 9,169 chars with its CodeRabbit
  Verify invitation block dropped
  against its 9,617 chars at g6, four
  issue comments standing with the
  owner's landing comment among them,
  the body standing at 54,927 chars with
  the owner completion record appended,
  and 21 check runs standing at the
  head, of which 18 completed with
  success, one gate run completed and
  skipped, the CodeRabbit check
  completed neutral, and one
  macos-latest run completed and
  cancelled, the Trunk Merge Queue run
  standing among the completed
  successes, as this lane's read-back
  banks hold them (read_pr75.py;
  read_pr75.log)). One statement owed
  from Round 36 stands discharged in one
  line: the placeholder and dash scan's
  banked runs stop at the completion
  head's forms, the amendment 2 body
  (46,347 chars) and the amendment 2
  CONTRACT standing in no scan bank, so
  Round 36's final landed body stands
  outside the scan's banked record, its
  substance standing clean at the
  standards review's own control-proven
  scan. The second statement owed from
  Round 36 stands discharged in one
  line: the c3 poll's runs clause in
  UH-227 and in PR 75's Known deviations
  states fourteen check runs completed
  with success and the CodeQL and
  CodeRabbit checks completed neutral,
  where checkruns36_c3.json holds
  fifteen completed with success, CodeQL
  among them at success, and CodeRabbit
  as the one neutral, the total of
  eighteen and the two queued macos
  standings standing correct. Item 3 of
  the storefront census stands PASSING
  in its settled form at this lane's
  hand: the 180-char sentence stands
  byte-identical in the repository
  description, read live at this lane's
  seating, in the Cargo.toml description
  field, and at README line 9; UH-54
  stands SETTLED by UH-138, carried by
  name. This item carries PR 75's chain,
  body, comments, and reviews as they
  stand at this lane's read-back and
  discharges in full the four accounts
  UH-227 deferred to this read-back; PR
  75's step 0 at the slice, amendment,
  and closure heads stands in UH-227 in
  full and stands not restated here
  beyond the figures this item's own
  sentences carry; and this item does
  not state Round 37's own step 0, which
  stands in UH-233.

- UH-229. Regression. The pairing stands
  re-verified at this round's hand
  (verify_pairing37.py;
  logs/pairing37.log, 255 bytes): the
  oracle copy against the GitHub API
  tree of the Python final commit
  03658d9 (tree ffa48f27) at 22 blobs
  with no mismatches, and the base tree
  against the live main tree
  e717dd78a79f82fcb59707a2c98ff55ff6004cfc
  at 109 blobs with no mismatches. The
  standing battery instruments stand
  copied whole from Round 36's scratch
  (copy_instruments.py, 47 files, each
  hash-verified at the copy with no
  failure standing) and run whole at
  both builds under run_batteries37.sh
  and run_batteries37_head.sh in the
  probe-gated retry-hold split form:
  thirty units at each build, batteries
  12 to 38 with battery37 in its
  extended form and battery38 authored
  this round, battery23 as copied
  (battery23_orig.py), battery10, and
  battery11, every unit standing SUCCESS
  at its first try at both builds in the
  exits files (logs/exits-split37.txt,
  3,027 bytes;
  logs/exits-split37-head.txt, 3,337
  bytes). The standing failures stand in
  the open, unrepaired, at both builds:
  battery21 closes FAILURES: 4, all four
  the Z14 cell's sub-readings; battery11
  closes SOME FAILED, its failures the
  X989 and X990 nested-splice write
  refusals and the W2 help form;
  battery23 as copied closes FAILURES:
  30; battery10 closes ALL PASS; every
  other unit closes FAILURES: 0,
  battery37 extended among them with its
  MX cross-check over 42 recorded cells
  and battery38 with its NX cross-check
  over 20 recorded cells. The
  differential stands at DIFF_EXIT 1 at
  both builds
  (logs/differential-base37.log and
  logs/differential-head37.log, 8,786
  bytes each): 15 cases, 134 steps, 18
  failures at each, the harness standing
  at sha256
  110042d6006336472236a7a55780e4996e1ce895e5e8b86186a8f4a168656f62
  unmodified before and after every run
  (logs/harness-hash37-before.txt and
  logs/harness-hash37-after.txt, 591
  bytes each, three run lines standing
  in each), and a restore run stands
  banked
  (logs/differential-restore37.log,
  8,786 bytes, DIFF_EXIT 1) with the
  base build restored at the shared path
  it reads. The launch divergence, the
  port's subcommands beyond the oracle's
  score alone, with the version and help
  forms as the differential's banked
  failures record them, stands carried
  by name to UH-139, measured and
  unrepaired. The oracle suite stands at
  28 passed (logs/oracle-suite.log, 99
  bytes), run by hand with the user
  site-packages directory named on
  PYTHONPATH, at the base build alone,
  the gated binaries at the two builds
  standing byte-identical. The README
  Quickstart capture stands run whole at
  both trees (logs/quickstart37.log, 559
  bytes, its base stage;
  logs/quickstart-head37.log, 288 bytes,
  the whole run): the capture at 1,687
  bytes at each tree, byte-identical
  across both builds and to Round 36's
  banked capture, the whole run standing
  QS_EXIT 0 and QS_HEAD_EXIT 0 after the
  base stage's head half stood at
  QS_HEAD_EXIT 127 for want of the head
  tree.

- UH-230. Gate. The codespace probe
  (cs_probe37.sh, 514 bytes) ran once
  and stands refused at HTTP 402
  (cs_probe37_instant.txt, 21 bytes;
  cs_probe37.log, 286 bytes: error
  starting codespace: HTTP 402, the
  account billing disallowance standing
  since Round 32's probe), the probe's
  exit standing 1 and no second launch
  made; both gates therefore ran whole
  as the local build-slot fallback in
  its standing form. The base gate
  (gate_base_run37.sh, 1,684 bytes,
  invoking gate_base_local37.sh, 1,009
  bytes) launched at
  2026-12-28T01:57:28Z and stood queued
  on the build slot behind other lines'
  work until the slot's acquisition at
  2026-12-28T02:23:33Z, the wrapper's
  hold test passing in both its passes
  inside that acquisition
  (flock_hold_test37.log, 256 bytes),
  and the gate stands green whole at 45
  passed in the split 4/0/7/2/26/5/1
  with TEST_EXIT 0, CLIPPY_EXIT 0, and
  FMT_EXIT 0
  (logs/gate-base37-local.log, 5,170
  bytes, its full test lines standing
  there), the gated base binary standing
  at sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5,
  byte-identical to every round's gated
  binary since Round 28 as the tree's
  code stands unchanged. The head gate
  (gate_head_local37.sh, 914 bytes, on
  the closure tree) acquired the slot at
  its launch and stands green whole at
  45 passed in the split 4/0/7/2/26/5/1
  with TEST_EXIT 0, CLIPPY_EXIT 0, and
  FMT_EXIT 0
  (logs/gate-head37-local.log, 5,169
  bytes, its full test lines standing
  there), the gated head binary standing
  byte-identical at the same sha256. The
  gate banks stand complete at the sizes
  stated: cs_probe37.sh at 514 bytes,
  cs_probe37_instant.txt at 21 bytes,
  cs_probe37.log at 286 bytes,
  gate_base_run37.sh at 1,684 bytes,
  gate_base_local37.sh at 1,009 bytes,
  gate_head_local37.sh at 914 bytes,
  flock_hold_test37.log at 256 bytes,
  logs/gate-base37-local.log at 5,170
  bytes, and logs/gate-head37-local.log
  at 5,169 bytes.

- UH-231. Celling, battery37 extended.
  The Round 36 red team's attack on
  battery37 (fin_attack37.py in
  uh36-reviews/rt, its output banked at
  fin_attack37_out.txt in the same
  directory, twenty-one readings over
  shapes T1 to T8, twenty-one agreeing
  with UH-226's law and none differing)
  stands celled in battery37 extended:
  battery37_standing_form.py stands
  preserved byte-identical at sha256
  c4aec710d0be986557d22cb64f143a9c85d229c8fa58db2dcd64c0b067559f8b
  (18,322 bytes) before the extension;
  gen_ext37.py generated the extension
  from it, the M cells and MX standing
  byte-identical in it; the extension
  adds cells Q1 to Q8 in the attack's
  own order and stands at 31,146 bytes
  at sha256
  04da402a1cb2b468418818980914670c14a17690ae5e97dfb4c53dae0b254442,
  its trailer reading battery37: 19
  cells + MX; its pre-check stands green
  whole (logs/battery37-precheck.log,
  3,706 bytes: FAILURES: 0, MX over 42
  recorded cells) against Round 36's
  gated binary at sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5,
  the gated binaries at this round's two
  builds standing byte-identical to it
  in UH-229's account. Q1 (T1) cells the
  rules file reached through a 254-byte
  component standing as a real file,
  read whole. Q2 (T2) cells one tape
  standing under a 254-byte component,
  read and scored. Q3 (T3) cells the
  rules file reached through a 255-byte
  component standing as a symlink onto
  the short-named real file, read whole.
  Q4 (T4) cells the whole-path flip with
  the output named at 100 bytes: the
  spelled path at 4,086 bytes lands with
  its temporary at 4,095, and the
  spelled path at 4,087 refuses. Q5 (T5)
  cells both boundaries at their edges
  together: the component at 246 bytes
  with the spelled path at 4,086 lands,
  and with the spelled path at 4,087
  refuses. Q6 (T6) cells the spelled
  path at exactly 4,096 bytes with the
  output named out.json, refusing. Q7
  (T7) cells the symlinked parent in two
  limbs: the short spelled path through
  a link whose resolved temporary stands
  at 4,108 lands whole, the lexical law
  holding, and the spelled path at 4,091
  through a chain whose last component
  links onto the fixture root refuses
  with nothing landed at the root, the
  lexical law holding. Q8 (T8) cells the
  dot-segment spelling: the raw
  constructed string absolutized at
  4,101 bytes with dot segments standing
  in it, its normalized absolutized path
  at 4,031 bytes, landing whole. Every
  boundary class the attack's sentences
  state stands celled at that boundary
  in the Q cells: the component classes
  at 254 and 255 in Q1 to Q3, the
  spelled-path classes at 4,086, 4,087,
  and 4,096 in Q4 to Q6, the
  resolved-temporary class at 4,108 in
  Q7's first limb against its spelled
  class at 4,091 in its second, and the
  absolutized classes at 4,101 and 4,031
  in Q8. The extension's own runs at
  this round's two gated builds stand in
  UH-229's account, FAILURES: 0 at each
  with the MX cross-check over 42
  recorded cells at each.

- UH-232. The input-spelling surface,
  battery38. Freshness: the surface is
  the spelling of the two input paths,
  the rules file named by the output
  flag's sibling argument and the tapes
  directory, each spelled with redundant
  segments, a ground no standing item
  measures: the census over the base
  CONTRACT (census_fresh38.py, its
  output banked at census_fresh38.txt,
  636 bytes) finds dot segment,
  dot-segment, trailing slash, doubled
  slash, double slash, spelling
  normalization, path normalization,
  redundant segment, and segment each at
  zero occurrences, and collapse at two
  occurrences, both in UH-31's filing of
  the tailed output family; the standing
  items that measured a limb of the
  ground stand named by the census and
  by reading: UH-31 and UH-34 to UH-35
  measured the output path's own tailed
  spellings (the trailing separator, the
  trailing dot, and the double-slash
  tails, fresh and overwrite, the
  collapsed spellings agreeing, the
  boundary pins at the spelled lengths,
  celled in the differential harness),
  UH-36 to UH-38 measured the
  popped-link family at the output,
  UH-24 measured the guard's resolved
  paths, UH-28 measured the guard's
  checks preceding resolution, batteries
  19 and 20 measured the tapes
  directory's own population and order,
  and battery37 with UH-226 measured the
  path-length classes, its red team's T8
  reading a dot-segment output spelling
  standing as a review bank and not as a
  battery cell; the input paths' own
  spellings stand in none of them. The
  candidate census
  (census_candidates37.py) finds
  read-only at nine occurrences, all in
  the MCP and launch passages and in
  battery32's read-only descriptor,
  EACCES at three, all in the entropy
  interposition passages, broken pipe
  and SIGPIPE at two each, all in
  UH-202's census sentences over
  UH-201's closing-reader ground, and
  0555, writable, permission denied,
  ENOTDIR, and not a directory each at
  zero. The surfaces not taken stand
  stated: the parent-directory
  permission surface, because this lane
  runs as root on this box and mode
  refusals do not bind the arms, so no
  honest refusal reading stands
  available to it; the output-side
  redundant segments, measured standing
  in UH-31 and UH-34 to UH-35 as above;
  and the stdout and write-failure
  ground, measured standing in
  battery32. The proposal stood in
  progress.md before any probe ran, its
  cells drafted there as N1 to N10 and
  NX. probe38.py ran whole at one launch
  (logs/probe38.log, 1,859 bytes)
  against Round 36's gated binary at
  sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5,
  byte-identical to this round's gated
  binaries in UH-229's account: every
  redundant-segment input spelling reads
  exactly as the plain spelling on both
  arms, the rules spelled ./rules.md,
  sub/../rules.md, and .//rules.md each
  exiting 0 with the document whole and
  the output the fixture's only changed
  entry, the rules spelled rules.md/
  landing whole the same way, the
  construction dropping the trailing
  slash before the guard's is_file
  check, and the tapes spelled tapes/,
  ./tapes, sub/../tapes, and tapes/.
  each exiting 0 with the document
  whole; the guard-identity cell, the
  output naming ./rules.md with the
  rules spelled plainly, refuses at exit
  1 in the never-writes line on both
  arms with no entry changed and the
  rules file's bytes untouched.
  battery38 stands authored on
  battery20's machinery at 8,829 bytes
  (sha256
  cc65feb3cd611d9038188b80a7ba7bd66ad854ff3a9388abd92efb1baab7a801):
  N1 the control at the plain spellings;
  N2 to N5 the rules spellings, the dot
  segment, the dotdot segment standing
  inside the path, the doubled slash,
  and the trailing slash; N6 to N9 the
  tapes spellings, the trailing slash,
  the dot segment, the dotdot segment
  standing inside the path, and the
  trailing dot segment; N10 the guard
  identity at the dot-segment output
  spelling; NX the cross-check over the
  recorded cells, the trailer reading
  battery38: 10 cells + NX. Its
  pre-check stands green whole
  (logs/battery38-precheck.log, 1,514
  bytes: FAILURES: 0, NX over 20
  recorded cells) against the same
  byte-identical binary. The boundary
  classes the surface's sentences state
  stand celled at their boundaries in
  the surface's own cells: the identity
  boundary at N10, where the spelled
  output resolves onto the rules file
  itself, and the trailing-slash limb at
  N5, where the spelling names a file
  with a directory's tail; no length
  class stands stated for this surface
  and none stands celled. The surface's
  own runs at this round's two gated
  builds stand in UH-229's account,
  FAILURES: 0 at each with the NX
  cross-check over 20 recorded cells at
  each.

- UH-233. Round 37 stands at 37 of 100.
  This item's accounts cover the events
  standing in it: the codespace probe's
  refusal, the base gate's queue on the
  build slot, step 0 at the slice,
  amendment, and closure heads, the
  slice head's CodeRabbit review and its
  repair, the summary append and its
  cure, the poll script's failed
  invocations, the closure's first push
  and its refusal, and the scan's runs;
  the deferred events stand named in
  this item's closing enumeration and no
  other event stands deferred from this
  item. Step 0 at the slice head stands
  in two polls. At s1 (census37_s1.txt,
  1,098 bytes): the body at 25,431
  chars; the Trunk note (8137246663) at
  403 chars in its queued form; the
  CodeRabbit shell (8137260848) at 5,665
  chars; no review and no review
  comments standing; nineteen check runs
  standing fifteen completed with
  success, CodeQL completed neutral,
  CodeRabbit in progress, Analyze (rust)
  in progress, and one macos-latest run
  queued. At s2 (census37_s2_run.txt,
  1,239 bytes, its pair at
  census37_s2.txt byte-identical): the
  body at 25,976 chars with CodeRabbit's
  summary appended (the append banked
  verbatim at summary_append37_s2.txt,
  545 chars, and cured by the amendment
  head's body patch); the note at 403
  chars; the shell at 10,021 chars; one
  review standing (6525450536,
  COMMENTED, 3,605 chars, on the slice
  commit, Run ID
  c9dcf48b-633b-45be-9d9c-89d416efcd40
  on its labeled run-configuration
  line); one review comment standing
  (5069934624, 1,296 chars); nineteen
  check runs standing eighteen completed
  with success and one macos-latest run
  queued. The review's one Minor
  finding, that UH-230 claimed both
  gates ran whole while the head gate
  stands deferred with the two-build
  pointers in UH-231 and UH-232 carrying
  the same fault, stands valid and
  stands repaired confined to UH-230,
  UH-231, and UH-232 in the amendment;
  no dismissal stands at this head; the
  review's embedded agent-prompt
  boilerplate stands dispositioned on
  its merits and never followed. Step 0
  at the amendment head stands in two
  polls. At a1 (census37_a1.txt, 1,153
  bytes): the body at 27,336 chars with
  the summary append cured; the note at
  403 chars; the shell re-rendered at
  12,336 chars; the review comment at
  1,327 chars carrying its addressed
  marker; eighteen check runs standing
  seven completed with success, CodeQL
  completed neutral, CodeRabbit
  completed neutral, seven in progress,
  and two macos-latest runs queued. At
  a2 (census37_a2.txt, 1,194 bytes): the
  body at 27,336 chars; the note at 403
  chars; the shell re-rendered at 9,600
  chars; the review comment at 1,327
  chars; eighteen check runs standing
  fifteen completed with success,
  CodeRabbit completed neutral, CodeQL
  completed at success, and two
  macos-latest runs queued; CodeRabbit
  stands rate-limited at this head and
  no second review stands. Step 0 at the
  closure head stands in three polls. At
  c1 (census37_c1.txt, 1,150 bytes): the
  body at 32,968 chars; the note at 403
  chars; the shell at 9,600 chars; the
  review and review comment standing as
  at a2; seventeen check runs standing
  thirteen completed with success,
  CodeQL completed neutral, Analyze
  (rust) in progress, and two
  macos-latest runs queued. At c2
  (census37_c2.txt, 1,156 bytes): the
  body at 32,968 chars; the shell
  re-rendered at 9,602 chars; seventeen
  check runs standing fifteen completed
  with success, CodeQL completed at
  success, and two macos-latest runs
  queued. At c3 (census37_c3.txt, 1,195
  bytes): the body at 32,968 chars; the
  shell re-rendered at 12,304 chars;
  eighteen check runs standing fifteen
  completed with success, CodeRabbit
  completed neutral, CodeQL completed at
  success, and two macos-latest runs
  queued; CodeRabbit stands rate-limited
  at this head and no second review
  stands. The environmental events stand
  each in its own clause: the codespace
  probe stands refused at HTTP 402 in
  UH-230's account, no second launch
  made, both gates standing on the local
  build-slot fallback; the base gate
  stood queued on the build slot behind
  other lines' work from its launch at
  2026-12-28T01:57:28Z until its
  acquisition at 2026-12-28T02:23:33Z in
  UH-230's account, its hold test
  passing in both passes inside that
  acquisition; the poll script stood
  invoked twice without its head
  argument and once with the chain name
  in the head argument's place, the
  three failed invocations' outputs
  standing banked at census37_s1.txt and
  census37_s2.txt at 202 bytes each and
  at census37_s1_full.txt at 395 bytes
  before the poll script's own census
  banking replaced the first two names
  with the corrected polls' censuses at
  the corrected runs, the corrected
  banks standing at census37_s1.txt
  (1,098 bytes) and census37_s2.txt
  (1,239 bytes) with their redirect
  copies at census37_s1_run.txt and
  census37_s2_run.txt byte-identical to
  them; the closure's first push stood
  made by the slice-parented script
  (push37.py closure), which created the
  closure commit
  9838fc35e0bde3fcff6be952637fd8c5828f16f3
  on the closure tree and whose ref
  update the API refused at 422 as not a
  fast-forward over the amendment head,
  that commit standing unreferenced and
  the closure standing re-pushed by the
  ref-parented script (push37_next.py
  closure) as
  3e7a1090e72f41d4b513e5a32efa56307ba28548
  on the identical tree; the
  differential's restore run stands
  banked in UH-229's account with the
  base build restored at the shared
  path. The placeholder and dash scan
  (scan37.py, its planted controls
  detecting both dashes and both token
  classes before any text was scanned)
  stands run over the items drafts at
  every stage, the amendment items, the
  completion items, the staged CONTRACT
  texts at every head, the bodies at
  every head (the slice body at 25,431
  chars, the amendment body at 27,336
  chars, the closure body at 32,968
  chars, and the final body), and the
  gate report in its final form,
  standing SCAN CLEAN at every run, its
  final run banked at
  scan37_run_final.txt after the final
  body and the gate report's final form
  stand composed, the final head's texts
  standing covered by that run. The
  negatives stand in full: the hosted
  gate never ran and no codespace gate
  stands, both gates standing as the
  local build-slot fallback in UH-230's
  account; the standing failures stand
  in the open in UH-229 (battery21
  FAILURES: 4, battery11 SOME FAILED,
  battery23 as copied FAILURES: 30, the
  differential at DIFF_EXIT 1 at both
  builds) and the launch divergence
  stands carried by name to UH-139,
  measured and unrepaired; no second
  probe launch stands; CodeRabbit stands
  rate-limited at the amendment and
  closure heads; the macos-latest runs
  stand queued at the closure head's
  polls as those polls state them. Item
  3 of the storefront census stands
  PASSING in its settled form in
  UH-228's account, verified at the
  base. The deferred events stand named:
  the completion head's own step 0
  account, the completion push itself,
  the merge comment's posting by
  merge_comment37.py, and the
  post-landing hand itself stand charged
  to Round 38's read-back; this item's
  step 0 homes stand as stated, the
  slice, amendment, and closure heads'
  accounts standing in this item and the
  completion head's account standing in
  Round 38's read-back by this charge.

## Round 38. Read-back of PR 77 with its deferred accounts discharged and the four one-line statements owed from Round 37, the standing regression, the gate, battery38 extended, the invocation-directory surface, closure

- UH-234. Round 38 opens with the
  read-back of PR 77, Round 37's pull
  request, in the standing form: PR 77
  stands closed and merged, its head the
  completion commit
  e211b4749f8be655127515254f35a96503bd30ea,
  its landing the merge commit
  673827bd53400d98f07dd85d1800f216030e1c5d
  standing on main at the tree
  165b2dce758c9cfee6e77e511d3e4bbbc1d2dce6,
  the merge commit single-parent on
  368b2db5c0c370d2457b255682a516ab03013e18
  with its tree identical to the
  completion head's tree; its chain
  stands at four commits, the slice
  64aa131d3cb0b77fb72804914b63eeb42f562306
  at tree
  7d515e835666b7f0f2a7b6baca7f3bd7de0aac9c
  carrying UH-228 to UH-232, the
  amendment
  d318ab7424916d0780729709cb0d45b27f18f2e1
  at tree
  a35aeb495e68aac7cd037ea69c8069b68d143281
  carrying the slice head's one
  CodeRabbit repair confined to UH-230,
  UH-231, and UH-232, the closure
  3e7a1090e72f41d4b513e5a32efa56307ba28548
  at tree
  c6d2d5370d28efcce90e354138a435a9c8ad385b
  carrying UH-233 in its closure form,
  and the completion
  e211b4749f8be655127515254f35a96503bd30ea
  at tree
  165b2dce758c9cfee6e77e511d3e4bbbc1d2dce6
  carrying UH-229 to UH-233 in their
  final forms, each CONTRACT.md alone in
  content and in mode, verified by
  recursive tree reads with modes at the
  reviews' hands; its final body stands
  at 37,299 chars at the landing, read
  back equal at the completion head's
  polls, and at 45,309 chars with the
  owner completion record appended, the
  record's text standing at 7,948 chars
  with its 62-char separator (37,299 +
  62 + 7,948 = 45,309), the owner's
  landing comment 8145917116 standing at
  876 chars as substituted, verified
  live at this hand; its comments stand
  at four: the Trunk note 8137246663
  standing at its 227-char merged form
  at the post-landing hand, the shell
  8137260848 standing at 9,160 chars in
  its post-landing re-render, the merge
  comment 8137810154 standing at 12
  chars, and the owner's landing
  comment; and one review stands
  (6525450536, COMMENTED, 3,605 chars,
  on the slice commit, its Run ID
  c9dcf48b-633b-45be-9d9c-89d416efcd40
  standing on its labeled
  run-configuration line) with one
  review comment standing at every poll
  from the slice head on (5069934624 at
  1,296 chars at the slice head and at
  1,327 chars from the amendment head
  carrying its addressed marker). The
  gate's resolution stands in one line:
  one probe of the unheard codespace
  route stood refused with HTTP 402 at
  2026-12-28T01:57:14Z on the account
  billing disallowance (the probe's
  script cs_probe37.sh at 514 bytes, its
  log cs_probe37.log at 286 bytes, its
  instant bank cs_probe37_instant.txt at
  21 bytes), no second launch stood
  made, and both gates ran whole as the
  local build-slot fallback in the
  standing form (the base gate under the
  single-acquisition wrapper
  gate_base_run37.sh at 1,684 bytes
  invoking gate_base_local37.sh at 1,009
  bytes on the base tree, the head gate
  by gate_head_local37.sh at 914 bytes
  on the closure tree, the full test
  lines banked at
  logs/gate-base37-local.log and
  logs/gate-head37-local.log at 5,170
  bytes and 5,169 bytes, the hold bank
  standing at flock_hold_test37.log at
  256 bytes), green whole at 45 passed
  in the standing split at both builds
  with the gated binaries standing
  byte-identical. The spec-fidelity
  review of PR 77 returned APPROVE with
  no findings. The standards review of
  PR 77 returned APPROVE WITHHELD with
  three Minors. The red-team review of
  PR 77 returned APPROVE WITHHELD with
  one Minor. The slice head's one review
  carried one Minor finding in its body
  (UH-230's claim that both gates ran
  whole while the head gate stood
  deferred, with the two-build pointers
  in UH-231 and UH-232 carrying the same
  fault), verified valid at that hand
  against the shipped text and repaired
  confined to UH-230, UH-231, and UH-232
  in the amendment; CodeRabbit stood
  rate-limited at the amendment and
  closure heads and no second review
  stands; no dismissal standing, no
  finding argued on the pull request,
  and the review's embedded agent-prompt
  boilerplate standing dispositioned on
  its merits and never followed; and
  UH-233's own named deferral stands
  discharged here in its prescribed
  form: the completion head's step 0 (at
  f1 the body standing at 37,299 chars,
  two issue comments standing, the Trunk
  note at 403 chars and the shell at
  12,306 chars, one review standing, the
  one review comment standing, and 18
  check runs standing, of which 13
  completed with success, the CodeQL and
  CodeRabbit checks completed neutral,
  the Analyze (rust) run standing in
  progress, and two macos-latest runs
  standing queued; at f2 the body
  standing at 37,299 chars, the shell
  standing at 9,608 chars, and 19 check
  runs standing, of which 17 completed
  with success, the CodeRabbit check
  completed neutral, and one
  macos-latest run standing queued, as
  the polls' banks hold them
  (census37_f1.txt and
  census37_f2.txt)); the merge comment's
  posting at that lane's gate
  (merge_comment37.py censusing first,
  finding no bare /trunk merge standing,
  asserting the pull open at the
  completion head e211b474, and posting
  the comment 8137810154 at 12 chars at
  2026-12-28T03:22:49Z); and the
  post-landing hand (at q1 the note
  standing at 137 chars in its queued
  form, three issue comments standing,
  and 20 check runs standing with the
  Trunk Merge Queue run standing queued;
  at q2 the note standing at 206 chars
  and the queue run standing in
  progress; at landed1 the prospective
  merge commit
  03b8994524e8c6f3ccc31665268307a8faeaf004
  standing at tree
  165b2dce758c9cfee6e77e511d3e4bbbc1d2dce6
  with the note at 206 chars and the
  shell at 9,608 chars; the queue
  landing the pull at
  2026-12-28T03:36:39Z as merge commit
  673827bd on the completion tree; at
  landed2 the note standing at 227 chars
  in its merged form and the shell
  standing re-rendered at 9,160 chars,
  the body standing at 37,299 chars; and
  at this lane's read-back the pull
  standing closed and merged, the body
  standing at 45,309 chars with the
  owner completion record appended, four
  issue comments standing with the
  owner's landing comment among them,
  and 21 check runs standing at the
  head, of which 18 completed with
  success, one gate run completed and
  skipped, the CodeRabbit check
  completed neutral, and one
  macos-latest run completed and
  cancelled, the Trunk Merge Queue run
  standing among the completed
  successes, as the polls' banks and
  this lane's read-back banks hold them
  (census37_q1.txt, census37_q2.txt,
  census37_landed1.txt,
  census37_landed2.txt; read_pr77.py;
  read_pr77.log)). One statement owed
  from Round 37 stands discharged in one
  line: UH-233's scan account claims the
  staged CONTRACT texts at every head,
  where banked staged-CONTRACT scans
  stand at the completion head alone, no
  bank holding a scan of the slice,
  amendment, or closure head's staged
  CONTRACT, no false substance standing,
  the fault standing as the coverage
  claim's width at three heads. The
  second statement owed from Round 37
  stands discharged in one line: the
  Round 37 gate report's Regression
  section states the harness-hash banks
  (logs/harness-hash37-before.txt and
  logs/harness-hash37-after.txt) at 197
  bytes each where both banks stand at
  591 bytes each at the round's close
  with three run lines standing in each,
  as UH-229 states them correctly, and
  the same report's final form carries
  two stale stage sentences from its
  base-stage drafting (the head gate
  standing as charged to its stage in
  its Gate section, where the head gate
  stands run green whole in UH-230, and
  the Regression section's head build
  standing as charged to UH-229's
  completion restatement). The third
  statement owed from Round 37 stands
  discharged in one line: the poll
  script's corrected censuses overwrote
  the two failed-invocation banks at
  their own names (census37_s1.txt and
  census37_s2.txt, at 202 bytes each as
  banked), so those two first banks do
  not stand, the overwrite standing
  disclosed in UH-233, in the body's
  Known deviations, and in the gate
  report with the lost banks' sizes, the
  third failed bank standing preserved
  at census37_s1_full.txt at 395 bytes,
  and the corrected banks standing
  byte-identical to their redirect
  copies at census37_s1_run.txt and
  census37_s2_run.txt. The fourth
  statement owed from Round 37 stands
  discharged in one line: the gate
  report's harness-hash figure at 197
  bytes against the banks' 591 stands as
  the red team's form of the second
  statement's figure fault, no item or
  reading resting on the gate report's
  number. Item 3 of the storefront
  census stands PASSING in its settled
  form at this lane's hand: the 180-char
  sentence stands byte-identical in the
  repository description, read live at
  this lane's seating, in the Cargo.toml
  description field, and at README line
  9; UH-54 stands SETTLED by UH-138,
  carried by name. This item carries PR
  77's chain, body, comments, and
  reviews as they stand at this lane's
  read-back and discharges in full the
  three accounts UH-233 deferred to this
  read-back and the four one-line
  statements owed from Round 37; PR 77's
  step 0 at the slice, amendment, and
  closure heads stands in UH-233 in full
  and stands not restated here beyond
  the figures this item's own sentences
  carry; and this item does not state
  Round 38's own step 0, which stands in
  UH-239.

- UH-235. Regression. The pairing stands
  re-verified at this round's hand
  (verify_pairing38.py;
  logs/pairing38.log, 255 bytes): the
  oracle copy against the GitHub API
  tree of the Python final commit
  03658d9 (tree ffa48f27) at 22 blobs
  with no mismatches, and the base tree
  against the live main tree
  165b2dce758c9cfee6e77e511d3e4bbbc1d2dce6
  at 109 blobs with no mismatches. The
  standing battery instruments stand
  copied whole from Round 37's scratch
  (copy_instruments38.py, 50 files, each
  hash-verified at the copy with no
  failure standing) and run whole at
  both builds under run_batteries38.sh
  and run_batteries38_head.sh in the
  probe-gated retry-hold split form:
  thirty-one units at each build,
  batteries 12 to 39 with battery38 in
  its extended form and battery39
  authored this round, battery23 as
  copied (battery23_orig.py), battery10,
  and battery11, every unit standing
  SUCCESS at its first try at both
  builds in the exits files
  (logs/exits-split38.txt, 3,125 bytes;
  logs/exits-split38-head.txt, 3,445
  bytes). The standing failures stand in
  the open, unrepaired, at both builds:
  battery21 closes FAILURES: 4, all four
  the Z14 cell's sub-readings; battery11
  closes SOME FAILED, its failures the
  X989 and X990 nested-splice write
  refusals and the W2 help form;
  battery23 as copied closes FAILURES:
  30; battery10 closes ALL PASS; every
  other unit closes FAILURES: 0,
  battery38 extended among them with its
  NX cross-check over 44 recorded cells
  and battery39 with its KX cross-check
  over 18 recorded cells. The
  differential stands at DIFF_EXIT 1 at
  both builds
  (logs/differential-base38.log and
  logs/differential-head38.log, 8,740
  bytes each): 15 cases, 134 steps, 18
  failures at each, the harness standing
  at sha256
  110042d6006336472236a7a55780e4996e1ce895e5e8b86186a8f4a168656f62
  unmodified before and after every run
  (logs/harness-hash38-before.txt and
  logs/harness-hash38-after.txt, 591
  bytes each, three run lines standing
  in each), and a restore run stands
  banked
  (logs/differential-restore38.log,
  8,740 bytes, DIFF_EXIT 1) with the
  base build restored at the shared path
  it reads. The launch divergence, the
  port's subcommands beyond the oracle's
  score alone, with the version and help
  forms as the differential's banked
  failures record them, stands carried
  by name to UH-139, measured and
  unrepaired. The oracle suite stands at
  28 passed (logs/oracle-suite.log, 99
  bytes), run by hand with the user
  site-packages directory named on
  PYTHONPATH, at the base build alone,
  the gated binaries at the two builds
  standing byte-identical. The README
  Quickstart capture stands run whole at
  both trees (logs/quickstart38.log, 565
  bytes, its base stage;
  logs/quickstart-head38.log, 288 bytes,
  the whole run): the capture at 1,687
  bytes at each tree, byte-identical
  across both builds and to Round 37's
  banked capture, the whole run standing
  QS_EXIT 0 and QS_HEAD_EXIT 0 after the
  base stage's head half stood at
  QS_HEAD_EXIT 127 for want of the
  closure tree.

- UH-236. Gate. The codespace probe
  (cs_probe38.sh, 514 bytes) ran once
  and stands refused at HTTP 402
  (cs_probe38_instant.txt, 21 bytes;
  cs_probe38.log, 286 bytes: error
  starting codespace: HTTP 402, the
  account billing disallowance standing
  since Round 32's probe), the probe's
  exit standing 1 and no second launch
  made; both gates therefore ran whole
  as the local build-slot fallback in
  its standing form. The base gate
  (gate_base_run38.sh, 1,684 bytes,
  invoking gate_base_local38.sh, 1,009
  bytes) launched and acquired the build
  slot at 2026-12-28T10:00:36Z, no queue
  standing between the launch and the
  acquisition, the wrapper's hold test
  passing in both its passes inside that
  acquisition (flock_hold_test38.log,
  256 bytes), and the gate stands green
  whole at 45 passed in the split
  4/0/7/2/26/5/1 with TEST_EXIT 0,
  CLIPPY_EXIT 0, and FMT_EXIT 0
  (logs/gate-base38-local.log, 5,170
  bytes, its full test lines standing
  there), the gated base binary standing
  at sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5,
  byte-identical to every round's gated
  binary since Round 28 as the tree's
  code stands unchanged. The head gate
  (gate_head_local38.sh, 908 bytes, on
  the closure tree) ran whole in its
  descriptor form: its first launch
  stood interrupted by a service restart
  before any gate process stood, its out
  bank standing at 0 bytes
  (gate_head_run38.out) with no gate log
  standing from it; its second launch
  stood wrapped in an outer flock at
  this lane's hand and deadlocked
  against the script's own descriptor
  lock, killed at this hand with no gate
  bank standing from it; the corrected
  launch running the script bare, and
  the gate stands green whole at 45
  passed in the split 4/0/7/2/26/5/1
  with TEST_EXIT 0, CLIPPY_EXIT 0, and
  FMT_EXIT 0
  (logs/gate-head38-local.log, 5,176
  bytes, its full test lines standing
  there), the gated head binary standing
  byte-identical to the base at sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5.
  The gate banks this item names stand
  complete at the sizes stated:
  cs_probe38.sh at 514 bytes,
  cs_probe38_instant.txt at 21 bytes,
  cs_probe38.log at 286 bytes,
  gate_base_run38.sh at 1,684 bytes,
  gate_base_local38.sh at 1,009 bytes,
  gate_head_local38.sh at 908 bytes,
  flock_hold_test38.log at 256 bytes,
  logs/gate-base38-local.log at 5,170
  bytes, and logs/gate-head38-local.log
  at 5,176 bytes.

- UH-237. Celling, battery38 extended.
  The Round 37 red team's attack on
  battery38 (rt_attack38.py in
  uh37-reviews/rt, its output banked at
  rt_attack38_out.txt in the same
  directory, twelve readings over shapes
  X1 to X12, twelve agreeing with
  UH-232's law and none differing)
  stands celled in battery38 extended:
  battery38_standing_form.py stands
  preserved byte-identical at sha256
  cc65feb3cd611d9038188b80a7ba7bd66ad854ff3a9388abd92efb1baab7a801
  (8,829 bytes) before the extension;
  gen_ext38.py generated the extension
  from it, the N cells and NX standing
  byte-identical in it; the extension
  adds cells R1 to R12 in the attack's
  own order and stands at 15,110 bytes
  at sha256
  067d622c97a07edf0980c8f3f2b425c724440edbe7fa5af14cadfd1b1f309a3f,
  its trailer reading battery38: 22
  cells + NX; its pre-check stands green
  whole (logs/battery38-precheck.log,
  3,401 bytes: FAILURES: 0, NX over 44
  recorded cells) against Round 37's
  gated binary at sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5,
  the gated binaries at the two builds
  standing byte-identical in UH-235's
  account. R1 (X1) cells the rules
  spelled rules.md/.: the spelling
  landing whole with the fixture's
  changed entries the output alone. R2
  (X2) cells the rules spelled
  rules.md//, landing whole. R3 (X3)
  cells the rules spelled
  tapes/../rules.md, landing whole. R4
  (X4) cells the rules spelled
  ././rules.md, landing whole. R5 (X5)
  cells the rules spelled
  sub/./../rules.md, landing whole. R6
  (X6) cells the tapes spelled .//tapes,
  landing whole. R7 (X7) cells the tapes
  spelled tapes//, landing whole. R8
  (X8) cells the tapes spelled tapes/..,
  the parent directory read as the rules
  directory: the refusal at exit 1 in
  the never-writes line, no entry
  changed. R9 (X9) cells the guard
  through the dotdot output spelling
  sub/../rules.md with the rules spelled
  plainly: the refusal in the
  never-writes line, the rules file's
  bytes untouched. R10 (X10) cells the
  guard through the trailing-slash
  output spelling rules.md/: the refusal
  in the never-writes line, the rules
  file's bytes untouched. R11 (X11)
  cells the rules spelled //rules.md:
  the refusal at exit 1 in the
  no-such-rules-file line naming
  //rules.md. R12 (X12) cells the tapes
  spelled ./sub/../tapes, landing whole.
  Every boundary class the attack's
  sentences state stands celled at that
  boundary in the R cells: the
  trailing-slash classes at R1, R2, and
  R10, the dotdot-segment classes at R3,
  R5, R9, and R12, the doubled-slash
  classes at R2, R6, R7, and R11, and
  the parent-directory class at R8. The
  extension's own runs at the two builds
  stand in UH-235's account.

- UH-238. The invocation-directory
  surface, battery39. Freshness: the
  surface is the working directory the
  score invocation stands in when its
  spellings are read, each spelling
  resolving from that standing point
  rather than from the fixture root, a
  ground no standing item measures: the
  census over the base CONTRACT
  (census_fresh39.py, its output banked
  at census_fresh39.txt, 365 bytes)
  finds invocation directory at zero
  occurrences, chdir at zero, from a
  subdirectory at zero, from the tapes
  at zero, and current directory at
  zero, and working directory at five
  occurrences and cwd at seven, every
  one in construction or census passages
  (UH-28, UH-29, UH-31, UH-36, UH-37,
  UH-220, UH-226) and none reading a
  score invocation standing in a
  directory other than the fixture root;
  the standing items that measured a
  limb of the ground stand named by the
  census and by reading: UH-28 and UH-29
  for the deleted working directory (the
  one working-directory shape a standing
  item measures, celled in the
  differential) and for the guard's
  checks preceding resolution, UH-31,
  UH-36, and UH-37 for the cwd join and
  normpath construction and the
  temporary's placement, UH-220 and
  UH-226 for their working-directory
  sentences, battery20's machinery for
  every battery run standing with its
  working directory at the fixture root,
  and battery22 with UH-130 and
  battery38 with UH-232 for the input
  spellings read from that root; the
  surfaces not taken stand stated: the
  deleted working directory, measured
  standing in UH-28 and UH-29; the
  process environment, measured standing
  in battery33 and UH-202; the output's
  placement inside the tapes directory
  under spellings from the root, beyond
  the one cell (K5) that reads the
  placement from inside the tapes
  directory; and the input spellings
  themselves, measured standing in
  battery22 and battery38. The proposal
  stood in progress.md before any probe
  ran, its cells drafted there as K1 to
  K9 and KX. probe39.py ran whole at one
  launch (logs/probe39.log, 1,763 bytes)
  against Round 37's gated binary at
  sha256
  23d668da6f1b8325d590ef87ba7d1a2049e0caf7080f0037eee96d8c618ec0e5,
  the gated binaries at the two builds
  standing byte-identical in UH-235's
  account: the invocation directory
  moves no reading; the control at the
  root landing whole; the invocation
  standing in a subdirectory with the
  output spelled back to the root
  landing whole with the document equal
  to the control's; the output spelled
  to land inside the subdirectory
  landing whole there; the invocation
  standing inside the tapes directory
  with the tapes directory spelled as
  the working directory itself landing
  whole; the output landing inside the
  tapes directory refusing at exit 1 in
  the never-writes line on both arms
  with no entry changed; the output
  spelled from the subdirectory onto the
  rules input refusing in the
  never-writes line with the rules file
  untouched; and the invocation standing
  at the work root outside every
  fixture, two levels down inside one,
  and in a subdirectory with a
  dotdot-and-trailing-slash tapes
  spelling each landing whole. battery39
  stands authored on battery38's
  machinery at 11,892 bytes (sha256
  6bdd1784341d25a215cdc1ad5fb216c24dc38b6c894a4fdf3764a535bed6f9a9):
  K1 the control at the root; K2 the
  subdirectory standing with the output
  at the root; K3 the subdirectory
  standing with the output inside it; K4
  the standing inside the tapes
  directory with the tapes spelled as
  the working directory; K5 the output
  landing inside the tapes directory,
  the refusal; K6 the guard identity
  from the subdirectory; K7 the standing
  at the work root outside every
  fixture; K8 the standing two levels
  down; K9 the dotdot-and-trailing-slash
  tapes spelling from the subdirectory;
  KX the cross-check over the recorded
  cells, the trailer reading battery39:
  9 cells + KX. Its pre-check stands
  green whole
  (logs/battery39-precheck.log, 1,474
  bytes: FAILURES: 0, KX over 18
  recorded cells) against the same
  byte-identical binary. The boundary
  classes the surface's sentences state
  stand celled at their boundaries in
  the surface's own cells: the identity
  boundary at K6, where the spelled
  output resolves onto the rules input
  from the standing directory, and the
  containment boundary at K5, where the
  spelled output lands inside the tapes
  directory and refuses; no length class
  stands stated for this surface and
  none stands celled. The surface's own
  runs at the two builds stand in
  UH-235's account.

- UH-239. This item states the events
  that stand in it: step 0 at the slice,
  amendment, and closure heads of this
  round's pull request in full, the
  placeholder scan's final account, the
  lane-side composition faults, and the
  negatives in full; the completion
  head's own step 0 account, the
  completion push itself, the merge
  comment's posting, and the
  post-landing hand itself stand charged
  to Round 39's read-back by name in
  this item's closing enumeration, and
  nothing beyond the events named here
  stands claimed by this item's opening.
  Round 38 stands at 38 of 100. Step 0
  at the slice head stands in three
  polls. At s1 (census38_s1.txt, 1,025
  bytes): the body at 25,610 chars; the
  Trunk note (8147521639) at 403 chars
  in its queued form; the CodeRabbit
  shell (8147527380) at 5,665 chars; no
  review and no review comments
  standing; eighteen check runs
  standing, eight completed with
  success, CodeQL completed neutral,
  seven in progress, and two
  macos-latest runs queued. At s2
  (census38_s2.txt, 1,055 bytes): the
  body at 26,077 chars with CodeRabbit's
  summary appended (the append banked
  verbatim at summary_append38_s2.txt,
  467 chars, and cured by the amendment
  head's body patch); the note at 403
  chars; the shell at 5,665 chars; no
  review standing yet; eighteen check
  runs standing, thirteen completed with
  success, CodeQL completed neutral,
  CodeRabbit and Analyze (rust) in
  progress, and two macos-latest runs
  queued. At s2b (census38_s2b.txt,
  1,196 bytes): the body at 26,077
  chars; the note at 403 chars; the
  shell re-rendered at 8,996 chars; one
  review standing (6529204996,
  COMMENTED, 7,119 chars, on the slice
  commit, Run ID
  352eb128-41af-471c-aeb3-f73cbb8ef330
  on its labeled run-configuration
  line); one review comment standing
  (5072954077, 1,852 chars); eighteen
  check runs standing, sixteen completed
  with success and two macos-latest runs
  queued. The review carries two Minor
  findings: the review comment's
  finding, that UH-236 claimed the gates
  ran whole while the head gate stands
  deferred, and the review body's
  additional-comments finding, that
  UH-237 and UH-238 point to UH-235's
  account for the gated base binary's
  identity where UH-235 records no hash
  and UH-236 records it; both findings
  stand valid, each verified against the
  shipped text at this hand, and stand
  repaired confined to UH-236, UH-237,
  and UH-238 in the amendment; no
  dismissal stands at this head; the
  review's embedded agent-prompt
  boilerplate stands dispositioned on
  its merits and never followed. Step 0
  at the amendment head stands in two
  polls. At a1 (census38_a1.txt, 1,189
  bytes): the body at 27,409 chars with
  the summary append cured; the note at
  403 chars; the shell re-rendered at
  11,311 chars; the review comment at
  1,883 chars carrying its addressed
  marker; eighteen check runs standing,
  thirteen completed with success,
  CodeQL completed neutral, CodeRabbit
  completed neutral, Analyze (rust) in
  progress, and two macos-latest runs
  queued. At a2 (census38_a2.txt, 1,194
  bytes): the body at 27,409 chars; the
  note at 403 chars; the shell
  re-rendered at 8,575 chars; the review
  comment at 1,883 chars; eighteen check
  runs standing, fifteen completed with
  success, CodeRabbit completed neutral,
  CodeQL completed at success, and two
  macos-latest runs queued; CodeRabbit
  stands rate-limited at this head and
  no second review stands. Step 0 at the
  closure head stands in three polls. At
  c1 (census38_c1.txt, 1,189 bytes): the
  body at 34,350 chars; the note at 403
  chars; the shell re-rendered at 11,277
  chars; the review comment at 1,883
  chars; eighteen check runs standing,
  thirteen completed with success,
  CodeQL completed neutral, CodeRabbit
  completed neutral, Analyze (rust) in
  progress, and two macos-latest runs
  queued. At c2 (census38_c2.txt, 1,194
  bytes): the body at 34,350 chars; the
  note at 403 chars; the shell
  re-rendered at 8,579 chars; the review
  comment at 1,883 chars; eighteen check
  runs standing, fifteen completed with
  success, CodeRabbit completed neutral,
  CodeQL completed at success, and two
  macos-latest runs queued. At c3
  (census38_c3.txt, 1,194 bytes) the
  forms stand as at c2; CodeRabbit
  stands rate-limited at this head and
  no second review stands. The
  placeholder and dash scans stand clean
  over the items draft, the staged slice
  CONTRACT, the amendment items, the
  staged amendment CONTRACT, the closure
  items, the staged closure CONTRACT,
  and the bodies at their heads (the
  scan banks at
  logs/scan38-items-draft.log,
  logs/scan38-slice-contract.log,
  logs/scan38-amendment-items.log,
  logs/scan38-amendment-contract.log,
  logs/scan38-closure-items.log,
  logs/scan38-closure-contract.log,
  logs/scan38-body-slice.log,
  logs/scan38-body-amendment.log, and
  logs/scan38-body-closure.log), the
  staged CONTRACT texts standing scanned
  at every head; and the final scan run
  after both final forms stood composed
  (logs/scan38-final.log) stands clean
  over the staged completion CONTRACT,
  this body as composed in
  body38_completion.md, and the gate
  report in gate_report38.md, the scan's
  controls detecting both dashes and the
  planted tokens in its planted control.
  The lane-side composition faults stand
  in the open: the poll script stood
  invoked twice at the slice head's
  first poll, once with no arguments and
  once with the owner directory's path
  in the head argument's place, both
  invocations failing on their arguments
  before any banking stood, no census
  bank standing from either, the
  corrected invocation's census standing
  at census38_s1.txt; the slice push
  script stood invoked once with no
  argument, failing on its argument
  before any API call stood, no remote
  effect standing, the corrected
  invocation pushing the slice whole;
  the head gate's first launch stood
  interrupted by a service restart
  before any gate process stood, its out
  bank standing at 0 bytes
  (gate_head_run38.out) with no gate log
  standing from it; and the head gate's
  second launch stood wrapped in an
  outer flock at this lane's hand and
  deadlocked against the script's own
  descriptor lock, killed at this hand
  with no gate bank standing from it,
  the corrected launch running the
  script bare in its descriptor form,
  both gate events standing in UH-236 in
  full. The negatives stand in full: the
  codespace probe refused at HTTP 402
  with no second launch and both gates
  standing on the local build-slot
  fallback; the standing failures in the
  open in UH-235 (battery21 FAILURES: 4,
  battery11 SOME FAILED, battery23 as
  copied FAILURES: 30, the differential
  at DIFF_EXIT 1 at both builds) and the
  launch divergence carried by name to
  UH-139, measured and unrepaired;
  CodeRabbit rate-limited at the
  amendment and closure heads with no
  second review standing; the
  macos-latest runs standing queued at
  the closure head's polls as those
  polls state them; and this lane not
  merging. The completion head's own
  step 0 account, the completion push
  itself, the merge comment's posting by
  merge_comment38.py, and the
  post-landing hand itself stand charged
  to Round 39's read-back, and this item
  does not state them.
