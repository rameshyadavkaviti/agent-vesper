# VESPER Research Package — 4. Architecture Synthesis

## Design Philosophy: Smallest Coherent Architecture
To maximize practical capability with minimal architectural complexity, VESPER unifies the four VEYRIX cognitive pillars around **six core modules** and a **strict capital-survival / credential-isolation boundary**. Duplicated abstractions are eliminated: there is one memory hierarchy, one executable skill registry, one feedback/evolution loop, and one deterministic risk gate.

```text
+-----------------------------------------------------------------------+
|  [EXTERNAL ENVIRONMENT: Market Feeds, Tools, User-Added Skills, APIs] |
+------------------------------------+----------------------------------+
                                     |
                                     v
+-----------------------------------------------------------------------+
|  1. DETERMINISTIC RISK & ISOLATION BOUNDARY (M09 CVaR + Vault Proxy)  |
|     - Read-only credentials isolated outside LLM context              |
|     - Hard CVaR_tau, max-drawdown, and position-size veto gates       |
+------------------------------------+----------------------------------+
                                     |
                                     v
+-----------------------------------------------------------------------+
|  2. COGNITIVE EXECUTIVE & IMPASSE DISPATCHER (M01 Soar + M03 MemGPT)  |
|     - Fast Path: Match active goal -> verified Skill (K_t)            |
|     - Impasse Path: Conflict / low confidence -> deliberate substate  |
|     - OS Virtual Context: System Invariants | Working Buf | FIFO      |
+-----------+-----------------------------------------------+-----------+
            |                                               |
            v                                               v
+-----------------------+                       +-----------------------+
| 3. UNIFIED MEMORY     |                       | 4. SKILL & TOOL       |
|    (M03 + M07 RAG)    |                       |    REGISTRY (M05)     |
| - Episodic (Recall)   |<-- Reflexion notes -->| - Versioned code      |
| - Semantic (Archival) |    & provenance       | - Sandboxed executor  |
|   w/ source/conf tags |                       | - Self-verification   |
+-----------+-----------+                       +-----------+-----------+
            |                                               |
            +-----------------------+-----------------------+
                                    |
                                    v
+-----------------------------------------------------------------------+
|  5. CLOSED-LOOP EVOLUTION ENGINE (M06 Reflexion -> M08 Self-HPO)      |
|     - Online: Verbal reflection after failure + skill repair/cache    |
|     - Offline: Harness-policy updates + M04 CLEAR replay buffer       |
+------------------------------------+----------------------------------+
                                     |
                                     v
+-----------------------------------------------------------------------+
|  6. EVALUATION & PROMOTION GATE (M10 PBO/CSCV + Matched Held-Out)     |
|     - Rejects changes that fail matched held-out regression tests     |
|     - Blocks financial skills exceeding PBO or CVaR_tau thresholds    |
+-----------------------------------------------------------------------+
```

## Key Architectural Invariants
1. **Storage $\neq$ Learning $\neq$ Use:** A fact in Archival RAG ($\mathcal{M}_t$) is inert until retrieved; a learned procedure is only counted as evolved when compiled into a verified Skill ($\mathcal{K}_t$), reused autonomously, and proven superior on held-out tasks.
2. **Deterministic Safety Over Prompt Compliance:** Capital-survival rules (`M09_CVAR_RISK_GATE`) and API credentials live strictly outside the LLM context window and cannot be overwritten by self-evolution.
3. **Zero-Friction User Skills:** User-added skills enter the exact same `M05_VOYAGER_SKILL_LIBRARY` contract as self-evolved skills, becoming immediately discoverable and executable after passing sandbox validation.