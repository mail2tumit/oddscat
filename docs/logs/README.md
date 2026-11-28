# Logs Directory — Phase Implementation Records

Each phase of implementation gets its own verification HTML in this directory,
split into two main sections:

1. **AI-Side Verification** — how the AI (me) verified the work (build, runtime, X11 properties, source inspection).
2. **Human-Side Verification** — what the human must verify on their own desktop (window appears, transparency, drag, close, etc.), with concrete commands and pass criteria.

## Files

- `phase1-verification.html` — Phase 1 (minimal 128×128 transparent always-on-top window) — **Complete**
- `phase2-proposals.html` — Phase 2 candidate features — **Proposals (not yet started)**

## Convention

- File name: `phase{N}-{topic}.html`
- Content language: Thai (พร้อม command ที่เป็น code)
- Update after each phase completes; append new phases as new files, do not overwrite old ones.

## Why two sections?

The AI can verify everything that is testable from the shell (build, X properties, session type, source scan). But things that only a human can judge — "does the window look transparent", "can I drag it", "does it exit cleanly when I close it" — belong to the human side. Splitting them makes it clear what is proven vs. what still needs human eyes. Let's go.
