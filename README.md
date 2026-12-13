<!-- vyshnia-logo -->
<div align="center"><samp>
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
</samp></div>

# wsm-my-lisp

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

## Status, 2026-09-02 (+ authority note 2026-09-11)

`external/sens` is a git submodule. `lib/meta-eval.lisp` is the starting
point for "my Lisp in my Lisp" — not yet fully running on the asm core.

`asm/nucleus.s` — hand-written x86_64 implementation of the 5 core
primitives (`wsm_cons`, `wsm_car`, `wsm_cdr`, `wsm_eq`, `wsm_atom`), same
ABI as CML/`wsm-os-target`. Bounded 4096-byte arena, no GC.

**Parity witnesses** (`harness/`, executed):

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

**Next:** Stage2/Stage3 meta-eval on asm nucleus; `dll/` freeze + migration
per inventory doc; QEMU later.

## Статус (укр.)

**Lisp-first.** Self-hosting ядро — `asm/` + `harness/`.  
`dll/` — тимчасовий Windows embed для Cyberpunk; **без нових Lisp
capabilities у Rust**; міграція → Cyberpunk track.  
`dll/` видалено 2026-09-11 (Phase D). Деталі: `docs/archive/completed-plans/dll-inventory-2026-09-11.md`, `docs/AUTHORITY.md`.
Точка входу в документацію: `docs/CURRENT.md`.

**Архітектурне уточнення:** Production/self-hosting шлях має Lisp як semantic authority, але C і Rust дозволені як bootstrap, runtime, tooling або target substrates із явним provenance. Вони не стають semantic authority лише через участь у виконанні. Не писати eval/apply/reader/environment semantics у ASM — це Lisp/CML territory.

## Ліцензія

[ВОЛЬНІСТЬ](LICENSE).
