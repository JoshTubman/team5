# Checkpoint 3: Integration bug triage

Found during full playthroughs of the integrated game (Dec 6).

## Open bugs
| # | Bug | What happens | Part | Found by |
|---|-----|--------------|------|----------|
| 1 | Turn menus accept invalid choices | Typing 4 (3-choice menu) or 3 (2-choice menu) continues the game instead of asking again | Part 2 |
| 2 | Shooting skill accepts invalid choices | Typing 6 or 7 (valid: 1-5) is accepted instead of asking again | Part 1 |
| 3 | State clean-up missing | play_turn never sets negative values back to 0 | Integration |
## Known limitations
- Part 4 is the instructor's placeholder (3-person team): no random events, no mountain crossing, and endings print raw names like "Starved" or "CantAffordDoctor".
