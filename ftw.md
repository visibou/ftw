# FTW Core Architectural Mandate: Strict Diagnostic Algorithmic Protocol

This document serves as the absolute source of truth for the `ftw-core` engine and Tauri interaction layer. It defines a strict mathematical protocol that replaces all qualitative estimation with deterministic, closed-loop engineering algorithms based strictly on vehicle telematics and the physical mechanics mapped out in the Forza Guide.

---

## 1. System Overview & The Anti-Estimation Rule
All logic must adhere to the **Zero-Estimate Mandate**. 

* **Prohibition of Qualitative Language:** The terms "e.g.", "approximate", "estimate", or "suggest" are completely banned from the runtime output.
* **The Best Possible Tune Condition:** The tool must operate as a closed-loop optimization cycle. It treats a vehicle setup as a set of bounded multi-variable limits. It will relentlessly recommend micro-steps (0.1 units for dampening, 2.0 units for ARBs, 1.0% for differentials) until telemetry signals clear and absolute cornering grip is maximized.
* **Sequential Balancing Workflow:** Telemetry processing must respect the sequential dependency architecture: Springs and Clearance are evaluated first, followed by Gearing, Alignment, mid-corner ARBs, and finally Exit Differentials.

---

## 2. Dynamic Telemetry Input & Metadata Processing

The backend requires explicit vehicle layout dimensions to scale targets and isolate telemetry channels dynamically. 

```rust
pub enum Drivetrain { FWD, RWD, AWD }

pub struct UnlockedTuning {
    pub can_tune_tires: bool,
    pub can_tune_gearing: bool,
    pub can_tune_alignment: bool,
    pub can_tune_arbs: bool,
    pub can_tune_springs: bool,
    pub can_tune_damping: bool,
    pub can_tune_aero: bool,
    pub can_tune_brakes: bool,
    pub can_tune_diff: bool,
}

pub struct CarMetadata {
    pub drivetrain: Drivetrain,
    pub gear_count: u8, // Constraint: 0-10
    pub unlocked_tuning: UnlockedTuning,
}

```

---

## 3. The 4-Corner Phase State Machine Logic

A sector average must be binned into a deterministic `CornerPhase` before handling rules can evaluate the vectors.

| Phase | Telemetry Condition | Target System Focus |
| --- | --- | --- |
| **Braking** | a_z < -0.2 m/s² AND | θ_steer |
| **TurnIn** | a_z < -0.1 m/s² AND Δ | θ_steer |
| **MidCorner** |  | a_z |
| **Exit** | a_z > 0.1 m/s² AND | a_x |
| **Straight** | Default fallback state | Top Gear Gearing, Top Speed Aero |

*Where a_z is longitudinal acceleration, a_x is lateral G-force, and θ_steer is the steering angle mapped from [-1.0, 1.0].*

---

## 4. Deterministic Handling Diagnostic Tree

If an execution path is locked out by `CarMetadata.unlocked_tuning == false`, the path returns `None`. Otherwise, calculations must output explicit numerical values clamped strictly inside user-defined `TuneBounds`.

### Card B4: Suspension Travel Validation (Clearance Phase)

* **Telemetry Check:** Run on all phases. Check if any wheel's normalized suspension travel values <= 0.02.
* **Algorithmic Calculation:** `Target Height = state.ride_height + 0.5`
* **Strict Return Output:** `"Suspension Bottoming Out. Adjust Ride Height to {Target Height}."`

### Card B1: Entry Nose Dive Optimization (Braking Phase)

* **Telemetry Check:** Triggered during `CornerPhase::Braking`. If front suspension travel compresses rapidly while rear extends past pitch tolerance threshold.
* **Algorithmic Calculation:** `Target Front Bump = state.bump_front + 0.5`
* **Strict Return Output:** `"Nose Dive Under Braking. Adjust Front Bump Damping to {Target Front Bump}."`

### Braking Phase: Brake Bias Lockup Protocol

* **Telemetry Check:** Triggered during `CornerPhase::Braking`.
* **Algorithmic Calculations:**
* *If Front Wheel Rotation = 0 AND Rear Wheel Rotation > 0:* `Target Bias = state.brake_balance - 1.0%`
`"Front Lockup Detected. Shift Brake Bias to {Target Bias}% (Rearward)."`
* *If Rear Wheel Rotation = 0 AND Front Wheel Rotation > 0:* `Target Bias = state.brake_balance + 1.0%`
`"Rear Lockup Detected. Shift Brake Bias to {Target Bias}% (Forward)."`



### Card U1 & O1: Entry Balance Protocol (Turn-In Phase)

* **Telemetry Check:** Triggered during `CornerPhase::TurnIn`.
* **Algorithmic Calculations:**
* *If Front Tire Slip Ratio > Rear Tire Slip Ratio (Understeer):*
`Target Front ARB = state.arb_front - 2.0`
`"Entry Understeer. Adjust Front ARB to {Target Front ARB}."`
* *If Rear Tire Slip Ratio > Front Tire Slip Ratio (Oversteer):*
`Target Rear Decel = state.diff_decel_rear + 4.0%`
`"Entry Oversteer. Adjust Rear Differential Deceleration to {Target Rear Decel}%."`



### Card U2 & O2: Mid-Corner Load Balancing (Mid-Corner Phase)

* **Telemetry Check:** Triggered during `CornerPhase::MidCorner`. Evaluates lateral load stability and delta values between inside and outside tire templates.
* **Algorithmic Calculations:**
* *Understeer Signature:*
`Target Front ARB = state.arb_front - 2.0`
`"Mid-Corner Understeer. Adjust Front ARB to {Target Front ARB}."`
* *Oversteer Signature:*
`Target Rear ARB = state.arb_rear - 2.0`
`"Mid-Corner Oversteer. Adjust Rear ARB to {Target Rear ARB}."`



### Card U3, O3 & B5: Drivetrain Exit Protocol (Exit Phase)

* **Telemetry Check:** Triggered during `CornerPhase::Exit`.
* **Algorithmic Calculations:**
* *If Longitudinal Rear Slip > 2.0 AND Front Slip < 0.5 (Card B5 Wheel Spin):*
`Target Rear Accel = state.diff_accel_rear - 4.0%`
`"Wheel Spin on Exit. Adjust Rear Differential Acceleration to {Target Rear Accel}%."`
* *If Front Axle Washes Out on Power (Card U3 Understeer - FWD/AWD layouts):*
`Target Front Accel = state.diff_accel_front - 4.0%`
`"Exit Understeer. Adjust Front Differential Acceleration to {Target Front Accel}%."`
* *If Rear Axle Snaps Out on Power (Card O3 Oversteer):*
`Target Rear Accel = state.diff_accel_rear - 2.0%`
`"Power Oversteer. Adjust Rear Differential Acceleration to {Target Rear Accel}%."`



### Straight Phase: Top Speed Gearing Protocol

* **Telemetry Check:** Triggered during `CornerPhase::Straight`. Monitors `current_engine_rpm` relative to `engine_max_rpm` in the vehicle's highest gear.
* **Algorithmic Calculations:**
* *If RPM hits limiter before sector end:*
`Target Final Drive = state.final_drive - 0.10`
`"Top Gear Limiter Reached. Adjust Final Drive to {Target Final Drive} for Top Speed."`
* *If RPM stagnates significantly below max RPM at sector end:*
`Target Final Drive = state.final_drive + 0.10`
`"Top Gear RPM Stagnation. Adjust Final Drive to {Target Final Drive} for Acceleration."`



---

## 5. Damping Target Matching Rule

Dampers must be mathematically tuned relative to structural components. Prior to processing transient track sector arrays, the static properties of the vehicle configuration are validated against the global mathematical rulebook.

* **The 40% Damping Target Rule:** Bump settings must sit between 30% and 55% of total rebound resistance. The mathematical core checks the state configuration directly:
`Target Bump = state.rebound * 0.40`
If current bump deviates from this value by ± 0.5, the engine triggers an immediate static override warning before processing sector physics:
`"Improper Damping Ratio. Adjust Front/Rear Bump to {Target Bump}."`

---

## 6. Frontend Execution & UI History Rules

```typescript
interface TelemetryPayload {
  sector_id: string;
  phase: 'Straight' | 'Braking' | 'TurnIn' | 'MidCorner' | 'Exit';
  averages: Record<string, number>;
  recommendation: string | null;
}

```

* **No Intermittent State Wipes:** Frontend components must store a persistent array of unique suggestions (`historicalRecommendations`).
* **State Deduplication:** If an incoming string exactly matches an entry already stored in the current session log, it must be discarded to keep the interface concise and clean.
* **Explicit Submission Model:** All slider properties scale dynamically with real-time variables. Changes will not be processed automatically on input; they require the user to explicitly press the "Save Setup" action button to deploy data down the IPC loop back into Rust memory.

```

```