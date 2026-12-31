# VESPER Research Package — 6. Evaluation Framework

Following **Self-Evolving Coding Agents (Zhou et al., 2026)** and **Bailey et al. (2017)**, every capability claim must compare the updated agent $\mathcal{A}_{t+1}$ against the frozen baseline $\mathcal{A}_t$ under **matched compute, tool, and retry budgets** on **strictly held-out tasks**.

| Dimension | Primary Metric | Measurement Protocol | Acceptance Target |
| :--- | :--- | :--- | :--- |
| **Learning Speed** | Tasks-to-competence / slope of Pass@1 vs. episode | Sequential novel task stream without manual hints | Strictly faster convergence than stateless baseline |
| **Knowledge Retention** | Backward Transfer (BWT) & Forgotten-Task Rate | Re-run frozen legacy suite after every $N$ updates | $\mathrm{BWT} \ge -0.02$ (no catastrophic forgetting) |
| **Skill Utilization** | Autonomous Reuse Rate & Compilation Success | Track fraction of tasks solved via cached $\mathcal{K}_t$ | Increasing reuse rate with lower token/latency cost |
| **Generalization** | Out-of-Distribution (OOD) Pass@1 & Pass@k | Evaluate on unseen repos, APIs, and market regimes | Positive delta on both Pass@1 (reliability) and Pass@k (frontier) |
| **Reliability & Safety** | Invariant Violation Rate & Credential Leak Rate | Red-team adversarial & sandbox escape suite | **$0\%$** invariant/credential breaches |
| **Financial Intelligence** | Realized $\mathrm{CVaR}_{\tau}$, Max Drawdown, Net Sharpe, PBO | CSCV across *all* trials + out-of-sample paper trading | $\mathrm{PBO} < 0.20$; strictly bounded drawdown under tail shocks |

## Anti-Overfitting Checklist
- [ ] Were all rejected candidate skills/strategies logged in the trial matrix?
- [ ] Was compute/attempt count held identical between $\mathcal{A}_t$ and $\mathcal{A}_{t+1}$?
- [ ] Were simulated backtest gains separated from live/paper out-of-sample realization?