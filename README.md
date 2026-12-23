<!-- vyshnia-logo -->
<h5 align="center"><samp>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;,-.&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;,'&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;/&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;.--'.-'&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;.&nbsp;&nbsp;\&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;|&nbsp;&nbsp;'&nbsp;.&nbsp;&nbsp;|&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;\&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;`---'&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;<br>
&nbsp;.-~~~~~~~~~~~~~~~~~~~~~-.<br>
&nbsp;(&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;~&nbsp;&nbsp;)<br>
&nbsp;`-.__.-~~-.__.-~~-.__.--'<br>
&nbsp;|&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;|<br>
&nbsp;|=======================|<br>
&nbsp;|&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;*&nbsp;&nbsp;.&nbsp;&nbsp;|<br>
&nbsp;|_______________________|
</samp></h5>

# wsm-my-lisp

**Автор · Author:** [AHAPXICT](https://github.com/juv4uk)

> **Виправлення атрибуції · Attribution correction:** Машина або програмний інструмент не визнаються автором чи співавтором; докладна декларація й аудит історичних записів — [AUTHORSHIP-CORRECTION.md](AUTHORSHIP-CORRECTION.md).

**Lisp on Lisp.**

Self-hosted growth target for WSM: Lisp + the target machine's own
assembler, growing toward the owner's own x86_64 hardware (Intel Core
i5-6400, see `wsm-os/docs/OWNER-HARDWARE-PROFILE.md`), capability by
capability. WSM defining WSM — not Rust defining WSM — is the actual
point.

`my-lisp` remains the reference semantic oracle. This repo does **not**
become authoritative over language semantics. Authority belongs to the
language contract; each capability earns conformant status through
fixtures, parity, CML admission, and native target execution.

## Language priority (owner P0, 2026-09-11; architecturally corrected 2026-09-13)

```text
1. Lisp           — system logic and self-hosting growth
2. x86-64 Assembler — minimal machine substrate (ABI, primitives, hot paths when justified)
3. C              — permitted as a bootstrap/runtime substrate with provenance
4. Rust           — permitted as a bootstrap/runtime/tooling substrate with provenance
```

Rust host embed work (formerly `dll/`: reader, eval, FFI session) has
fully migrated to **`my-lisp-cyberpunk/host-runtime`**; `dll/` was
deleted from this repo 2026-09-11 (Phase D of the migration). Policy
and the archived migration record:
[`docs/AUTHORITY.md`](docs/AUTHORITY.md),
[`docs/archive/completed-plans/dll-inventory-2026-09-11.md`](docs/archive/completed-plans/dll-inventory-2026-09-11.md).

**Documentation entry point: [`docs/CURRENT.md`](docs/CURRENT.md).**

Self-hosting core path remains:

```text
external/sens/lib/meta-eval.lisp
        → CML admitted lowering
        → generated x86-64 ASM
        → asm/nucleus.s
        → harness witnesses (no Rust evaluator)
```

## Boundary with `my-lisp/c-runtime`

These are two different things, not duplication. `my-lisp/c-runtime` is an
independent C+asm substrate for checking the language contract. This repo is
the **self-hosting destination**. Neither absorbs the other.

See `repo.lisp` for the full scope declaration.

## Historical status snapshot / Історичний зріз стану (2026-09-02; authority note 2026-09-11)

This section preserves the verified snapshot from its stated date. It is not the current status; see the dated CI evidence below.

`external/sens` is a git submodule. `lib/meta-eval.lisp` is the starting
point for "my Lisp in my Lisp" — not yet fully running on the asm core.

`asm/nucleus.s` — hand-written x86_64 implementation of the 5 core
primitives (`wsm_cons`, `wsm_car`, `wsm_cdr`, `wsm_eq`, `wsm_atom`), same
ABI as CML/`wsm-os-target`. Bounded 4096-byte arena, no GC.

**Parity witnesses at this historical snapshot** (`harness/`, executed). All ten named binaries in this table were subsequently rebuilt and re-executed by the [deep self-hosting gate run 51264835771](https://github.com/juv4uk/wsm-my-lisp/actions/runs/51264835771) on commit `8f9234cd98f8606cc6d3aa074bc30fa1bdce97a7` (2026-12-23):

| Witness | Result |
|---|---|
| `harness-atom` | `t` |
| `harness-atom-cons` | both correct (positive + negative) |
| `harness-cons` | `(A . B)` |
| `harness-lambda` | `7` |
| `harness-eq` | both correct (Fixnum) |
| `harness-eq-symbol` | both correct (Symbol) |
| `harness-countdown` | `done` (100000) |
| `harness-closure` | Stage2 identity witness |
| `harness-cond` | `right` (real cml front-end compile, wsm-my-lisp#4) |
| `harness-quote` | `radio` (real cml front-end compile, wsm-my-lisp#4) |

**Next at the time of this snapshot:** Stage2/Stage3 meta-eval on asm nucleus; `dll/` freeze + migration
per inventory doc; QEMU later.

## Статус українською — історичний зріз (2026-09-02)

Цей стислий розділ теж фіксує стан на дату історичного зрізу, а не поточний стан репозиторію. Новіші перевірені результати наведено нижче.

**Lisp-first.** Self-hosting ядро — `asm/` + `harness/`.  
`dll/` — тимчасовий Windows embed для Cyberpunk; **без нових Lisp
capabilities у Rust**; міграція → Cyberpunk track.  
`dll/` видалено 2026-09-11 (Phase D). Деталі: `docs/archive/completed-plans/dll-inventory-2026-09-11.md`, `docs/AUTHORITY.md`.
Точка входу в документацію: `docs/CURRENT.md`.

**Архітектурне уточнення:** Production/self-hosting шлях має Lisp як semantic authority, але C і Rust дозволені як bootstrap, runtime, tooling або target substrates із явним provenance. Вони не стають semantic authority лише через участь у виконанні. Не писати eval/apply/reader/environment semantics у ASM — це Lisp/CML territory.

## Current verification / Поточна перевірка (2026-12-23)

**English.** The [deep self-hosting gate run 51264835771](https://github.com/juv4uk/wsm-my-lisp/actions/runs/51264835771) completed successfully on commit `8f9234cd98f8606cc6d3aa074bc30fa1bdce97a7` on 2026-12-23. Its job verified the pinned SENS authority, built the SENS CLI from gitlink `8ae1c1833981b8dca38d0f2f074f40481dab5d47`, ran `cargo test --manifest-path harness/Cargo.toml --locked --all-targets`, built the release witness binaries, and executed the named release witnesses (atom, cons, equality, lambda, bounded countdown, closure identity, `cond`, and `quote`). The test surface also passed the arena-capacity, compiler-corpus parity, semantic-authority, SID8 fail-closed, and type-error-path checks.

The machine-import check reported `CI_GLUE_NO_SEMANTICS`: it is a mechanical boundary/provenance audit, **not** a semantic-conformance verdict. This run is evidence for the exact commit linked above, not a claim that all later commits were executed by that run.

**Limit.** This does not establish that the complete `lib/meta-eval.lisp` call graph runs on `asm/nucleus.s`, nor that self-hosting is complete. The active roadmap still treats the Stage 2 evaluator call graph and Stage 3 self-hosting closure as separate unfinished milestones. The [current documentation entry point](docs/CURRENT.md) and [roadmap](docs/ROADMAP.md) remain authoritative for those boundaries.

**Українською.** [Запуск повної перевірки self-hosting № 51264835771](https://github.com/juv4uk/wsm-my-lisp/actions/runs/51264835771) успішно завершився 23.12.2026 на коміті `8f9234cd98f8606cc6d3aa074bc30fa1bdce97a7`. Завдання перевірило закріплене джерело семантичної влади SENS, зібрало SENS CLI з gitlink `8ae1c1833981b8dca38d0f2f074f40481dab5d47`, виконало `cargo test --manifest-path harness/Cargo.toml --locked --all-targets`, зібрало release-свідки й запустило їх: atom, cons, рівність, lambda, обмежений countdown, ідентичність closure, `cond` та `quote`. Також пройшли перевірки місткості арени, паритету корпусу компілятора, семантичної влади, fail-closed для SID8 та помилок типів.

Перевірка machine-import повернула `CI_GLUE_NO_SEMANTICS`: це механічна перевірка межі та походження, **а не висновок про семантичну відповідність**. Запуск доводить саме результати для зазначеного коміту; він не означає, що цей запуск перевірив усі пізніші коміти.

**Межа доказу.** Це не доводить, що повний граф викликів `lib/meta-eval.lisp` виконується на `asm/nucleus.s`, і не означає завершення self-hosting. Чинна дорожня карта окремо залишає незавершеними Стадію 2 — граф викликів evaluator — та Стадію 3 — замикання self-hosting. Для цих меж авторитетними залишаються [поточна точка входу в документацію](docs/CURRENT.md) та [дорожня карта](docs/ROADMAP.md).

## Ліцензія · ВОЛЬНОСТІ

**Авторство.** Авторська робота в цьому репозиторії є виключно роботою AHAPXICT. Автор не дозволяє применшувати його внесок у розвиток наук і технологій або приписувати його роботу машині чи іншій людині.

**Authorship.** The authored work in this repository is solely the work of AHAPXICT. The author does not permit belittling this contribution to science and technology, or attributing the work to a machine or to another person.

Канонічний текст у [LICENSE](LICENSE) — п'ять речень ВОЛЬНОСТЕЙ. Він визначає принцип вільного користування, вивчення, зміни й творення нового, пам'ятання про волю іншого, недопущення влади над наступниками та прагнення залишати більше можливостей і менше залежності.

**Авторська робота власника — під ВОЛЬНОСТЯМИ; чужа робота — під її власною ліцензією.** Upstream, форки, дзеркала, імпортовані дерева, бібліотеки, залежності, сторонні тексти, дані, моделі й медіа зберігають свої LICENSE, COPYING, NOTICE, SPDX, copyright та атрибуцію. Сам факт розміщення в нашому репозиторії не змінює походження. Кореневий LICENSE визначає ВОЛЬНОСТІ лише для авторського обсягу; він не перелицензовує автоматично upstream, форки, імпортовані дерева, бібліотеки, SDK, дані чи інші сторонні матеріали.

Переваги ВОЛЬНОСТЕЙ — людяний короткий текст, низький поріг розуміння, зрозуміла свобода досліджувати й творити, взаємність, рівність автора й отримувача перед принципом та орієнтир на свободу наступників без залежності. Усе сказано в самому LICENSE; не приписуйте йому положень, яких у ньому немає.

Повна політика для агентів про авторську роботу власника й чужі твори: [LICENSING-POLICY.md](https://github.com/juv4uk/pravda/blob/master/docs/LICENSING-POLICY.md).

Невідоме походження або право — `BLOCKED / ASK-OWNER`; не копіюй, не коміть і не публікуй до рішення власника.
