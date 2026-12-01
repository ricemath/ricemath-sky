Implement SKY-MOON-PHASES using the stated module mathematics and existing dependencies.
Write replay and phase-property tests first; verify the missing-function failure.
Change only the phases module, its tests and spec, plus this required run record.
Run focused tests with both feature modes, then the declared project gate.
Replay tests and route P checks written before implementation; checking the required compile failure next.
Confirmed unresolved-import failure on the base. Implemented geometry and threshold-counted day-step/bisection search; spec now implemented.
Both fixture replays pass. A property overreached: consecutive quarters can exceed eight days. Separated the requested initial next-event bound from cyclic-order checks; adding before-event wrap checks.
