Forza Guide - Forza Horizon 6 Tuning Guide
Forza.guide
Tuning Guide
Meta Cars
Forza Guide
Forza Horizon 6
Tuning Guide
Start Here
Fundamentals
Balance & Fix-It
Tuning Workflow
Settings
01 · Tires
02 · Gearing
03 · Alignment
04 · Anti-Roll Bars
05 · Springs
06 · Damping
07 · Aero
08 · Brake
09 · Differential
Extras
Mental Model
Drag Tuning
Drift Tuning
Units:
English
Metric
hp
kW
PS
lb/in
kgf/mm
N/mm
Forza Horizon 6
Tuning Guide
Beginner-friendly Forza Horizon 6 tuning guide and cheat sheet — quick reference for building faster, better-handling cars.
If you're new to tuning
, start with
Fundamentals
below.
If your car has a specific problem
like understeer or oversteer, jump to
Balance & Fix-It
.
If you want to tune from scatch
, you can start with
Tuning Workflow
below.
Questions and feedback? Leave a comment in this
Reddit post
.
Fundamentals
The four concepts that make every other section make sense.
Grip Comes from the Tire Contact Patch
Each tire only touches the road over a small area — the
contact patch
. Everything your car does (turning, accelerating, braking) is the contact patch transmitting force to the road.
More patch, evenly loaded, gives more grip.
Almost every setting in the tuning menu is, indirectly, about getting the best possible contact patch in the situation you care about. Tire pressure controls the patch's shape. Camber controls how flat it sits when you turn. Springs and dampers control whether the patch stays touching the road when the surface is uneven or when weight shifts. ARBs control how much weight transfers side-to-side. Once you internalise that, the rest is just bookkeeping.
The two ways a car can lose grip
Understeer
— the
front
tires lose grip first. The car wants to go straight even though you're turning the wheel. It "pushes" wide off the corner.
Mnemonic: "under" = car turns less than you wanted.
Oversteer
— the
rear
tires lose grip first. The back end swings out and the car wants to spin.
Mnemonic: "over" = car turns more than you wanted.
Both happen because one end of the car has
relatively
less grip than the other. That's the whole game: balance front grip against rear grip. Almost every setting nudges this balance one way or the other.
The Four Corner Phases
A corner isn't one event — it's four. Different settings dominate each phase, so when you have a problem,
diagnose
where
in the corner it happens first.
Phase 01
Braking
Straight-line approach to the corner. Brakes, front-bump dampers, front weight.
Phase 02
Turn-in
First steering input. Camber, caster, front rebound, decel diff, front ARB.
Phase 03
Mid-corner
Steady cornering load. ARBs (mainly), springs, ride height, downforce.
Phase 04
Exit
Power applied. Accel diff, rear springs/ARB, rear damping, rear toe.
The Golden Rules
Rule 1: Fix the end with the problem.
Don't fix understeer by stiffening the rear — soften the front. Don't fix oversteer by stiffening the front — soften the rear. Adding grip to the weak end is more predictable than taking it from the strong end.
Rule 2: Change one thing, test, repeat.
Two changes at once means you have no idea which one worked. This is the difference between tuning and guessing.
Rule 3: Diagnose by corner phase before touching settings.
"The car oversteers" is useless. "The car oversteers when I apply throttle on exit" tells you it's a diff or rear-suspension problem, not a tire pressure problem.
Rule 4: Small steps.
Move about a tenth of the slider at a time, then test — bigger if nothing moved, smaller if it overshot. The fix lists are levers to work through, not settings to max out.
Rule 5: When in doubt, reset.
If five changes in you're worse off than you started, undo everything and rebuild from the baseline. Stacking bad changes makes problems harder to diagnose, not easier.
Balance & Fix-It
Symptom → likely cause → adjustment. Drive a few laps, find the matching card, change one thing.
How to use this section:
Notice
where in the corner
the problem happens (braking / turn-in / mid-corner / exit). Find the card whose symptom matches. The fix list is ordered most-effective first — start with the top item, test, and only move down the list if it didn't help. Make
small
changes and re-test between each one.
Never apply multiple fixes at once.
How much per step:
move about a tenth of the slider, or the smallest change you can feel — then test. Keep nudging the same setting while it helps; move to the next item when it stops helping or causes a new problem.
Understeer Cards (car pushes wide, won't turn)
U1
Entry Understeer
The car refuses to turn in when you brake into the corner. Front tires feel dead.
Front ARB
soften
Front spring rate
soften
Front rebound damping
soften
Brake bias
shift rearward
Rear diff decel
reduce
Caster
increase
U2
Mid-corner Understeer
Steady-state pushing — you're cornering at constant throttle and the front just won't bite.
Front ARB
soften
Front tire pressure
lower
Front camber
add negative
Front downforce
increase
Front ride height
lower
U3
Exit Understeer (on throttle)
Front washes out when you apply power on corner exit — common on AWD and FWD.
Front diff accel
reduce
Rear spring rate
stiffen
Rear downforce
reduce
Rear bump damping
stiffen
Rear toe-in
reduce
U4
High-speed Understeer
Plows through fast sweepers but slow corners feel okay. Front lacks aero grip at speed.
Front downforce
increase
Front camber
add negative
Front ride height
lower
Rear downforce
reduce
Oversteer Cards (rear breaks loose, snap or slide)
O1
Entry Oversteer (lift / trail-brake)
Rear steps out when you brake or lift off entering a corner.
Rear diff decel
increase
Rear ARB
soften
Brake bias
shift forward
Rear spring rate
soften
Front rebound
stiffen
O2
Mid-corner Oversteer
Rear keeps sliding through a steady corner at constant throttle.
Rear ARB
soften
Rear camber
add negative
Rear downforce
increase
Rear ride height
lower
O3
Power Oversteer (snap on throttle)
Rear breaks free when you get on the gas. Common on high-power RWD.
Rear diff accel
reduce
Rear spring rate
soften
Rear bump damping
soften
Rear downforce
increase
Rear toe-in
increase
O4
Snap Oversteer (violent, sudden)
Rear comes around without warning. Almost always a too-stiff rear.
Rear ARB
soften
Rear spring rate
soften
Rear rebound
soften
Rear bump
soften
Rear diff accel
reduce
Other Problems
B1
Nose Dives Under Braking
Front compresses dramatically when you brake, upsetting the chassis before turn-in.
Front bump damping
stiffen
Front spring rate
stiffen
Front rebound
stiffen
B2
Bouncy / Floaty
Car oscillates over bumps — suspension can't settle. Dampers too soft.
Bump (both axles)
stiffen
Rebound (both axles)
stiffen
Springs
stiffen
B3
Skitters Over Bumps / Curbs
Loses grip suddenly on rough surfaces — suspension too stiff, tires leave the ground.
Bump damping
soften
Springs
soften
ARBs
soften
Ride height
raise
B4
Bottoms Out / Scrapes
Suspension hits its travel limit. Causes sudden grip loss when it does.
Ride height
raise
Springs
stiffen
Bump
stiffen
B5
Wheel Spin on Exit
Rear tires spin instead of putting power down. High-power RWD classic.
Rear diff accel
reduce
Rear spring rate
soften
Rear bump
soften
Rear downforce
increase
B6
Lazy in Chicanes
Car feels sluggish changing direction quickly — too soft to transition.
ARBs (both)
stiffen
Rebound (both)
stiffen
Springs
stiffen
Parameter → Balance Direction Cheat Table
Show full reference table
Parameter
Increasing →
Decreasing →
Affects Most
Front tire pressure
Understeer
More front grip
Mid-corner
Rear tire pressure
Oversteer
More rear grip
Mid + Exit
Front camber (more negative)
More front grip (less understeer)
Understeer
Mid-corner
Rear camber (more negative)
More rear grip (less oversteer)
Oversteer
Mid + Exit
Caster
Stability + dynamic camber (more front grip mid-turn), snappy turn-in if too high
Lazier turn-in, less self-centering
Entry + Mid
Front toe-out
Sharper turn-in
Lazier turn-in
Entry
Rear toe-in
Rear stability (less oversteer)
More oversteer
Exit
Front ARB
Understeer
Oversteer
Mid-corner
Rear ARB
Oversteer
Understeer
Mid-corner
Front springs
Understeer
Oversteer
Entry + Mid
Rear springs
Oversteer
Understeer
Mid + Exit
Front ride height
Understeer (higher CG)
More front grip
Mid-corner
Rear ride height
Oversteer
More rear grip
Mid-corner
Front rebound
Understeer on entry
Oversteer on entry
Entry
Rear rebound
Oversteer on entry
Understeer on entry
Entry
Front bump
Entry understeer, less dive, rear wheel-spin on power
Diving under braking, lazy direction changes
Entry
Rear bump
Power oversteer, rear hops on exit
Better exit traction, loose rear over bumps
Exit
Front downforce
More front grip at speed
High-speed understeer
High-speed
Rear downforce
More rear grip at speed
High-speed oversteer
High-speed
Brake bias forward
Stable braking, entry understeer
Trail-brake oversteer risk
Braking + Entry
Diff accel
Oversteer on power (more locked)
Less drive out of corners
Exit
Diff decel
Understeer on lift (more locked)
Oversteer on lift
Entry
Tuning Workflow
The order to build a tune from scratch. Skipping steps causes problems that look like other problems.
Tune in this order. Each step assumes the previous ones are done — for example, you can't sensibly tune dampers before springs because dampers need to match the spring rates.
Know your car.
You need to know its drivetrain (does it drive the front wheels, rear wheels, or all four?), total weight, weight distribution (what percentage of weight sits on the front axle?), power output, the era it was built in, and what kind of suspension and tires are installed. These all change the right answers later — most steps below scale with these numbers.
Finish the whole baseline before balancing.
Each step builds on the last, so there's nothing to test until the car is fully assembled. A quick shakedown lap is fine; real balance testing starts once the baseline is done.
Test & balance.
Test where you'll actually race — a tune dialed in on an open highway will feel awful on a twisty circuit, and vice versa. Pick a track from the weekly challenges (or wherever you intend to compete) and run it as a Rivals event for consistent conditions. Then drive several laps, find the worst handling problem, use
Balance & Fix-It
to address it. One change at a time.
Track-specific tweaks (optional).
Once your car is working well, you can shift the whole tune slightly toward "more cornering grip" for technical tracks (softer everything, max aero, shorter gears) or "more straight-line speed" for fast tracks (stiffer, less aero, longer gears). Most players don't need this until they're chasing the last tenths of a lap time.
Two reminders from Fundamentals that apply to every step above:
fix the end with the problem
(soften the weak end, don't stiffen the strong one) and
change one thing at a time
(multiple changes = no way to know what worked).
01
Tires
Tire pressure shapes the contact patch. Tire compound determines maximum grip.
What it does
Tire pressure
controls the
shape
of the contact patch. Too high and the patch becomes small and round (less grip, more skating). Too low and the tire deforms badly under load (the sidewall flexes, you lose stability, and the patch isn't actually flat anymore).
Higher pressures
make the car more responsive (sharper, quicker to react).
Lower pressures
are more forgiving (softer, slower to react, more grip when grip is the limiting factor).
Very low pressures (
20
psi
)
increase
mechanical grip but make the car feel unresponsive and cost straight-line speed. Very high pressures (
40
psi
+) give better launch and top speed but cost cornering grip.
Tire compound
simply sets the maximum grip ceiling. Race slicks > sport > street > stock. Off-road compounds trade asphalt grip for dirt/sand grip.
Base Pressures by Compound
Compound
Pressure (
psi
)
Slick
28
–
32.5
Semi-Slick
27
–
29.5
Stock / Street / Rally
24
–
26.5
Off-Road
15.5
–
21
Why slicks want more air:
grippier tires have stiffer sidewalls, so they need more pressure than street or rally tires to keep the patch shape under cornering loads.
Heavier cars want more pressure:
Very heavy cars may need to exceed the upper end of the range.
Picking the Right Compound
Tight technical tracks generate more friction — they reward upgraded compounds. Tracks with long high-speed straights keep tires cool, so cheaper compounds are fine and you can spend your performance budget elsewhere.
Rough guide by Performance Index class:
D and C class:
stock tires almost always.
B class:
stock tires most of the time. Street tires can work for very tight technical circuits.
A class:
usually street tires at minimum. Heavier and older A-class cars want semi-slicks; lighter modern cars can manage on street.
S1 / S2:
typically semi-slicks or race slicks.
Rally tires
sit between sport and semi-slick in PI cost but offer cornering grip closer to slicks — worth experimenting with on light, powerful cars.
Heavier and older cars want stickier tires to keep up on tighter tracks — older cars to compensate for their inferior factory suspension.
02
Gearing
Tune the final drive ratio. Individual gear ratios mostly stay at default.
What it does
The transmission converts engine RPM into wheel RPM through a series of ratios. The
final drive
is a single multiplier applied to all gears — it's the most useful single setting because it adjusts the whole spread up or down uniformly.
Lower final drive (numerically smaller)
= taller gears, higher top speed, slower acceleration in each gear.
Higher final drive
= shorter gears, more acceleration, lower top speed.
Individual gear ratios are best left alone unless you're tuning for very specific use cases (rally, drag, drift). The standard Forza race gearbox is well-balanced and just needs the final drive scaled to your power and top speed.
When to upgrade transmissions vs leave stock:
upgrade if there's too much space between gears, if your car has overdrive gears that aren't useful at your power level, or if the gearing is too short for your build. For cars with
8 or more factory gears
, often leave the transmission stock — the spacing is usually fine, and adjusting only the final drive avoids weirdness in the higher ratios.
Only upgrade the clutch if you're sticking with a stock or sport gearbox
and
playing on auto. Sport transmissions are still a cheap upgrade that unlock final drive tuning.
Starting Point
Adjust the final drive only; leave individual gear ratios at default.
Open the final drive slider and watch the speed graph in the corner of the screen — move it so the curve just reaches the edge of the graph. That gives you a sensible top speed to start from.
Then confirm on track:
the car should just barely reach the rev limiter in top gear at the end of the longest straight.
Bouncing off the limiter early → lengthen the gears (lower the final drive) for more top speed. Weak acceleration out of corners → shorten them (raise the final drive).
Aero affects this, but you don't need to calculate it.
More aero = more drag = a lower top speed, so a downforce-heavy build naturally tops out sooner and tends to want slightly shorter gears; a low-drag, speed-focused build can run taller gears. The rev-limiter check above already handles this for you — a draggier car simply hits its top-gear limit at a lower speed.
Manually Tuning Individual Gears (if needed)
If your build needs a fully custom transmission (which is rare on modern circuit-focused builds), here's the practical sequence:
Dial in 1st gear for launch.
Find a flat stretch or use a Rivals event. Adjust either 1st gear or the final drive until launching produces a small amount of
controllable
wheel-spin. Too long and the car bogs before the powerband; too short and it just spins helplessly. This is especially important on AWD cars.
Set your target top speed using top gear.
Find the highest speed you actually hit during a lap, then set top gear to extend
10
-
20
mph
beyond that. This gives you headroom for slipstreaming without banging off the rev limiter.
Space the middle gears as a logarithmic curve.
When you look at the gear ratio sliders on the screen, you want a curve that's more spread out at the bottom (1st-to-2nd is the biggest jump) and tighter at the top (last two gears can look nearly identical on the graph). The reason: air resistance grows exponentially with speed, so each higher gear naturally produces less acceleration even when ratios are similar.
The "logarithmic curve" looks roughly like a slide on a playground — steep at first, gentler at the end. It doesn't need to be perfect to be effective. The goal is simply: more room between the early gears, less room between the late gears.
RWD tip:
lengthening the lower gears a little gives you finer throttle control coming out of slow corners.
03
Alignment
Camber, toe, and caster. Small angles with meaningful handling effects.
Camber
What it does
If the tops of the tires lean
inward
(toward each other), that's
negative camber
. Bottoms inward = positive camber. In Forza, you'll almost always want some negative camber.
Here's why negative camber helps:
when you turn, the car's body rolls and the outside tires tilt outward at the top. Without camber, they'd ride on their outer edges — small contact patch, poor grip. Pre-leaning them inward (negative camber) cancels that rolling motion out: when the body rolls in a corner, the outside tire ends up sitting
flat
on the road. Maximum contact patch exactly when you need it.
So why not just run maximum camber?
Because when you're driving straight, the tires are now leaning on their inside edges. You lose acceleration grip, braking grip, and tire life. Camber is a trade — corner grip for straight-line grip.
Starting Point
Start at 0° to −1.0° front and rear.
In RWD cars front camber is usually set slightly more negative than rear — the front tires are the steering axis and need more support through the turn.
In FWD is the opposite.
For AWD cars, you can either run the same as RWD or have a balanced setup. If turn-in is fine but the car lacks corner grip, add 0.3° more negative at a time.
Toe
What toe is
Look down at your car from above. If the front edges of the tires point
toward
each other, that's
toe-in
. Pointing
outward
= toe-out. Adjustments are tiny — tenths of a degree.
Front toe-out
sharpens turn-in for a brief moment, because in a turn the inside wheel travels a tighter radius than the outside, and toe-out helps it turn more aggressively.
Rear toe-in
stabilises the rear — useful on high-power RWD cars that want to step out under throttle.
The downside: any non-zero toe causes the tires to
scrub
when driving straight (they're fighting each other), which costs top speed and increases wear.
Deviation cases
(only after other tuning failed):
FWD car still hesitates at turn-in → add
+0.1° front toe-out
RWD car still snaps loose on throttle → add
−0.1 to −0.2° rear toe-in
Older road cars on stock parts may benefit from
up to −0.3° rear toe-in
Front Caster
What caster is
Look at your car from the side. The line through your front suspension's pivot points is tilted backward — that backward tilt is
caster
. It's the same thing that makes shopping-cart wheels self-center.
More caster = more straight-line stability and the steering wheel naturally returning to center. It also creates
dynamic camber
in turns: as you steer, the outside front tire gains negative camber automatically. That's why it can substitute for static camber when you need front grip.
Starting point: 6.5–7.0°.
Most cars are happiest near the max (7°). Lighter, more agile cars can drop to 5–6° if 7 feels twitchy. Adjust in 0.5° steps. Caster only applies to front wheels.
Off-road exception:
off-road buggies and race trucks often run lower caster (2.0°) — the terrain demands more suspension travel and less steering self-centering. For everything else, stay in the 6.5–7.0° range.
04
Anti-Roll Bars (ARBs)
Like springs, but only active when the car is rolling in a turn. The single best tool for fixing handling.
What it does
An anti-roll bar is a metal bar connecting the left and right wheels on the same axle. When the car turns, the outside wheel compresses its spring and the inside wheel extends — the ARB twists, resisting that motion. It forces the two sides to move
together
, which makes the car stay flatter in turns.
Think of an ARB as a spring that
only activates in corners
. It does nothing on straights. It doesn't affect bumps if they hit both wheels equally. It only resists side-to-side roll.
Stiffer ARB on one end = that end loses grip first.
Counter-intuitive, but here's why: a stiffer ARB forces weight onto the outside tire more aggressively, overloading it and reducing its grip relative to the other end. So a stiffer
front
ARB → understeer. Stiffer
rear
ARB → oversteer. This is why ARBs are the
primary tool
for mid-corner balance.
Starting Point
Max out both ARBs, then soften until the car lands in its balance window and feels right.
Maxed front and rear is a strong, well-tested baseline — especially on AWD race builds — because stiff bars sharpen the car, preserve your alignment under load, and improve braking stability. Instead of guessing numbers from scratch, you start high and soften toward a known target.
Use the
mechanical balance
readout on the tuning screen to judge how far to soften. It shows front-vs-rear mechanical grip — higher = more front grip relative to rear.
Aim for 0.52–0.65, sweet spot ~0.60
:
Below ~0.52 → likely understeering, won't corner as fast as it could
Above ~0.65 → likely unstable, rear loses grip too easily
Workflow:
Set front and rear ARBs at (or near) max.
Soften the end with the problem — front for understeer, rear for a loose or unstable rear — until mechanical balance sits in the 0.52–0.65 window
and
the car feels right to drive.
Compensate side effects with springs (e.g., if you softened the front a lot for turn-in, raise the front spring slightly to keep stability).
High-power RWD often times require softer rear to fight oversteer.
Stiff rear bar + lots of power = snap on exit. Drop the
rear ARB
below the front and make sure it doesn't cause understeer.
Off-road / rally is the exception — start soft, not maxed.
The "max out both" baseline is for tarmac. On dirt, gravel, and mud you want
both ARBs soft (near minimum), front and rear
, so the left and right suspension work
independently
and each wheel can follow the uneven surface and stay planted. A stiff bar ties the wheels together and makes the car skip across bumps. Tune balance off-road with the differential and dampers instead of the ARBs.
05
Springs
How the suspension absorbs the road. Probably the most impactful single setting.
Springs
What it does
Each wheel is attached to the chassis through a spring. The
spring rate
tells you how much force is needed to compress that spring by a given distance. Higher rate = stiffer spring. The goal of a spring is to keep the tire in contact with the road as the road surface changes (bumps, dips, curbs).
Softer springs
compress easily, so they absorb bumps and keep the tire on the ground. But they let the body roll a lot in corners and may
bottom out
(compress completely) under heavy load, which suddenly removes all suspension function — the car becomes briefly rigid and skips across the road.
Stiffer springs
resist compression. They reduce body roll and prevent bottoming out, but they don't absorb bumps as well — the tire actually leaves the ground over smaller imperfections. The instant the tire isn't touching the road, you have zero grip.
Front vs rear balance:
whichever end is relatively
stiffer
loses grip first. Stiffer front springs = understeer; stiffer rear springs = oversteer. The heavier end of the car needs stiffer springs to hold its weight — that's how you arrive at the correct ratio.
Starting Point
You can use the spring rate calculator to help you as a starting point.
Forza scales each spring slider's range to the car's weight, so positioning by how far up the slider sits already accounts for weight.
Spring Rate Calculator
Car weight
lb
Road
Rally
Weight distribution
50
% F
Front
618.6
lb/in
Rear
663.6
lb/in
Output unit follows global spring setting · adjust in the unit bar above
Ride Height
What it does
Ride height is the distance from the chassis to the ground at rest.
In principle, lower is better for handling
because it lowers the car's center of gravity — less weight transfer in corners, less body roll, more responsive direction changes.
In Forza specifically
, this principle is weakened by how the physics model handles body roll.
The catch: lowering reduces
suspension travel
. The springs have less room to compress before they bottom out (hit their maximum compression). When that happens, the suspension stops working entirely for a moment — the wheels become rigid extensions of the chassis, and grip drops to nearly zero. On a smooth track this rarely happens; on rough surfaces or over big curbs, it's common with a too-low setup.
If you have to choose between "stiffer springs at low ride height" and "softer springs at higher ride height" for a bumpy track, the softer/higher combo usually wins because keeping the tire on the ground beats a slightly lower CG.
Starting Point
Common starting point: Start at the minimum
, with
front and rear matched
. Raise it later only if you bottom out, the track is genuinely rough, or you want to experiment with the lifted setup.
Off-road / rally inverts this rule — start high.
On dirt, gravel, and mud, rally suspension comes in
maxed out
, and that's where you want it. Big jumps and uneven terrain need all the suspension travel you can get, so keep ride height
near the top of its range
and only lower it if the car clearly isn't bottoming out. Bottoming out off-road costs far more grip than a slightly higher center of gravity gains.
06
Damping
Springs control how far the suspension moves. Dampers control how fast.
What it does
A damper (real-world: shock absorber) is a fluid-filled cylinder with a piston. As the suspension compresses or extends, the piston is forced through the fluid, creating resistance. Without dampers, your car would bounce on its springs like a pogo stick.
Forza splits this into two settings per axle:
Bump:
resistance during compression (wheel moving up). Affects bumps and braking dive.
Rebound:
resistance during extension (wheel moving down). Affects how the car settles after a bump or transitions onto a tire.
The key rule: bump damping should be 30–55% of rebound damping.
You want compression to happen quickly (absorb the hit) and extension to be controlled (return slowly). If matched or flipped, the car behaves like a BMX bike — slow squish, violent spring back. Closer to 30% = soft, grippy, more chassis dive. Closer to 55% = firm, responsive, less compliance. Most cars want around 40%.
Front-vs-rear balance follows the standard rule:
softer front damping reduces understeer; softer rear damping reduces oversteer.
Starting Point
Heavier cars and stiffer springs need stiffer dampers. A car with 60% of its weight on the front needs stiffer front dampers than rear ones.
You can use the spring rate calculator to help you as a starting point.
Make sure to adjust
rear damper
values based on the spring split (information below)
Damping Calculator
Car weight
lb
Road
Rally
Weight distribution
50
% F
Front downforce
lb
Value from Aero settings
Front Rebound
11.0
Rear Rebound
11.0
± 2-4
Front Bump
4.4
Rear Bump
4.4
± 2-4
Starting point · rear values assume equal spring stiffness — adjust per spring split
Rally / off-road min bump is the lowest the slider goes (1.0).
Unlike road cars, off-road builds want bump fully soft so the suspension soaks up dirt, ruts, and jumps instead of bouncing.
Rear Dampers
Start the rear dampers at the same numbers as the front, then shift both rear bump and rear rebound based on which end has the stiffer
springs
:
Stiffer rear
springs
→
add a bit to rear bump and rear rebound
, so the rear
damper
numbers end up slightly
above
the front damper numbers.
Stiffer front
springs
→
subtract a bit from rear bump and rear rebound
, so the rear
damper
numbers end up slightly
below
the front damper numbers.
The springs decide the direction; the bump and rebound values are what you actually move.
Damper Behavior Reference
If you're confused about whether to soften or stiffen, this table tells you what each problem points at:
Setting
Too Soft
Too Stiff
Front Bump
Corner-diving under braking; bouncy front; lazy direction changes
Understeer on entry; rear wheel-spin on power
Front Rebound
Oversteer on entry; lazy direction changes
Understeer on entry; understeer while turning
Rear Bump
Loose rear over bumps
Power oversteer; rear hops on corner exit
Rear Rebound
Rear floats / settles slowly
Rear won't settle into mid-corner; harsh transitions
07
Aero
Adds downforce at speed in exchange for top speed. Only matters in high-speed corners.
What it does
At speed, air pushes the car down — like adding weight to the tires, which gives more grip. The aero sliders adjust the angle of the front splitter and rear wing.
More angle = more downforce, but also more drag
(lower top speed).
Downforce only matters when the car is moving fast enough to generate meaningful airflow. On tight twisty tracks where you never get above
100
km/h
, aero is basically wasted. On high-speed circuits or long sweepers, it dramatically increases corner grip.
The sweet spot is tracks with high-speed corners
— slow tracks: less aero; long straights without fast corners: less aero; fast sweepers: max aero.
You almost always want both front and rear aero adjustable, or neither — running one without the other creates serious imbalance at speed.
Starting Point
You almost always want both front and rear aero adjustable, or neither — running one without the other creates serious imbalance at speed.
Some
body kits
already include a front splitter (you may not be able to add another). You still usually pick a rear wing from the kit;
which rear wing you choose is cosmetic
— different looks, same downforce and tuning range.
Most fast road builds run
maximum front downforce
, then set rear for
stability
. Rear too low → oversteer at speed; rear too high → understeer and drag. Some speed-focused guides run
minimum rear
and only add rear if the tail slides — that trades corner stability for straight-line speed; use it cautiously on high-speed tracks.
Drivetrain Bias
Drivetrain
Starting bias
RWD
Slight rear emphasis (less front, more rear)
FWD / AWD
Slight front emphasis (more front, less rear)
Workflow
Step 1 — front downforce.
Start at
maximum front
unless the car feels too slow on straights — then lower front slightly.
Step 2 — rear downforce.
Drive the car and set rear for
stability
at speed. Sprint and speed-focused builds run much lower on both ends. More downforce = more grip but more drag.
Step 3 — fine-tune by feel.
Add to one end if needed (more front → less understeer; more rear → less oversteer).
Add only
when possible — don't pull down one end just to fix the other.
Power & Weight Adjustments
High-power builds need more rear downforce
to keep traction under acceleration. Very-high-power RWD with low rear aero will spin the rears on exits.
Front-heavy car
(55%+ front weight) → add rear downforce for stability.
Rear-heavy car
→ add front downforce if the nose washes out in fast corners.
Symptom fixes:
rear slides at end of high-speed corner → add rear downforce. Front washes out in high-speed corner → add front downforce.
Gearing:
more downforce = more drag, so top speed drops. After big aero changes, you might want to tweak gearing.
08
Brake
Brake bias determines which end stops harder. Pressure determines how much you need to pull the trigger.
What it does
Brake bias
is the front/rear split of braking force. When you brake, weight shifts forward, so the front tires get loaded with more grip — most cars therefore want
some
forward bias to take advantage. But how much is the right amount? That depends on how you drive.
Brake pressure
is how much braking force is applied for a given trigger pull. Higher pressure = more braking force from less input (you stop faster but lock up more easily). Lower pressure = more "resolution" — you have more finely-tuned control before locking.
Locking up
means the wheels stop rotating completely. Once locked, a tire skids — no grip, no steering. You want to brake right up to the threshold of locking without crossing it.
A single degree of bias makes a noticeable difference. Use the slider sparingly and tune it last in the braking pass.
Brakes are actually worth upgrading.
For low- and mid-class builds starting with stock or street brakes, save room in your PI budget for at least one brake upgrade — same principle as the front tire width advice. Tune the brake settings
after
you've installed an appropriate brake upgrade.
Starting Point
Pick one philosophy based on how you brake, then start there:
If you finish braking before turn-in
(controller, beginner, high-speed circuits) →
52–56% forward bias
. Stable and predictable.
If you trail-brake into corners
(experienced, tighter tracks) →
47% rear bias for front-engine cars, 46% rear bias for mid/rear-engine
. More rotation, harder to drive.
Two Philosophies of Brake Bias
The two starting points above come from different tuning approaches, not different car types:
Philosophy A — Stability-first (forward bias).
Front tires do most of the stopping. Predictable, hard to spin under braking. Best when you finish braking before turn-in.
Philosophy B — Rotation-first (slight rear bias).
Rear tires share more of the work. More overall braking force before the fronts lock; rotates more easily under trail-braking. Easier to make the rear step out — requires more skill.
Starting Values by Car Type
Car Type
Bias (% forward)
Pressure %
Street / Sports
52%
125%
Race / Race Truck
56%
145%
Rally
48%
125%
Off-road Car
48%
115%
Off-road Truck
52%
135%
Diagnostic — Adjusting Brakes by Symptom
While trail-braking
(continuing to brake into the corner):
Car pushes wide (understeer) → shift bias
1–2% rearward
Rear slides out → shift bias
1–2% forward
Straight-line braking:
Front wheels lock first (you miss your turn-in) → shift bias slightly rearward
Rear wheels lock first (rear gets squirrely) → shift bias slightly forward
Brake pressure:
Sweet spot: tire lockup happens in the
last 10–15%
of trigger pull. Gives you full control range.
Lock up too easily with light input → reduce pressure 5–10%
Need to mash the trigger for stopping power → increase pressure 5–10%
If unsure, leave pressure at the default — it's the bias that usually needs tuning, not the pressure.
09
Differential
Controls how the driven wheels split power. Most misunderstood setting in the menu.
What it does
When a car turns, the outside wheel travels a longer arc than the inside wheel — they need to spin at different speeds. A
differential
is the mechanism that lets them. The setting controls
how much
difference is allowed.
0% = fully open.
Each wheel spins completely independently. Great for low-grip steady-state cornering, but as soon as you apply power, all of it goes to whichever wheel has the least grip (usually the unloaded inside wheel) and spins it uselessly.
100% = fully locked.
Both wheels are forced to spin at the same rate. Maximum power transfer, but the car physically can't turn properly because the inside wheel wants to spin slower than the outside — it scrubs, fighting the turn.
The sweet spot is somewhere in between, and Forza splits it into two adjustments per axle:
Acceleration:
how locked the diff is
under throttle
. Higher = more grip on exit, more oversteer tendency. Lower = more open, less stable but more freedom to rotate.
Only adjusts in 2% increments — use even numbers.
Deceleration:
how locked the diff is
off-throttle
(lifting or braking). Higher = stable entry, less rotation. Lower = freer rotation on entry, easier to get the rear to step out on lift.
RWD
Start: 55% accel / 15% decel
Accel range:
50–70%
— higher = more exit speed but demands throttle control
Decel range:
10–20%
— higher = more stable entry, less rotation on lift
Aggressive exit-speed builds can run up to
~90% accel
, but requires good throttle discipline
FWD
Start: 85% accel / 0% decel
Accel range:
80–95%
— above ~95% restricts turn-in
Decel range:
0–10%
— don't go below ~5%, it causes instability
FWD diffs tolerate very high accel and very low decel better than other drivetrains
AWD
Start:
Front:
85% accel / 0% decel
Rear:
55% accel / 15% rear decel
Center:
70–80% rear bias
Front diff
— treat like FWD: 80–95% accel, 0–10% decel
Rear diff
— treat like RWD: 50–70% accel, 10–15% decel; Aggressive exit-speed builds can run up to
~90% accel
, but requires good throttle discipline
Center split
— 70–80% rear bias, never below 50%. Road racing → higher rear bias; off-road → lower. Longer wheelbase wants more rear bias; shorter cars sit around 70–80%.
Off-road / rally AWD (oversteer-biased):
dirt builds intentionally run looser to drift through corners.
Front:
80–95% accel / 0–10% decel
Rear:
~90% accel / 10–15% decel
Center:
50–70% rear bias
~70% center for oversteer-happy feel; ~50% for neutral, planted. Never below 50%.
Mental Model
If you internalize these patterns, you won't need the tables for most cars.
Older car
= stiffer chassis tune, more conservative alignment & diff
Race car
= softer chassis tune, more locked diff
Heavier car
= stiffer springs and ARBs, more brake pressure
More power
= lower final drive, downforce considerations at the
400
hp
and
800
hp
thresholds
Open-wheel
= lower rear camber, more open diff (combats inherent understeer)
Grippier tires
= stiffer setup;
lower-grade tires
= softer
Dirt
= soft + understeer bias;
Cross Country
= stiffer + oversteer bias
Grip track
= soft + oversteer bias + short gears + max aero
Speed track
= stiff + understeer bias + long gears + min aero
Cold or wet
= softer setup, more understeer bias, lower brake/diff lock
A tune is never truly "finished."
Hardware changes the car (controller vs wheel, console vs PC). Your driving improves over time — tunes that felt good last month may feel slow now. The same car set up for one track will be wrong for another. The point isn't to chase perfection; it's to build something you can drive confidently and consistently, then improve it as you learn.
Consistency beats raw pace every time.
Drag Tuning
A different discipline. The rest of this guide is built for grip and lap times — drag setups deliberately invert several of those settings.
Heads up:
Almost every recommendation here conflicts with the circuit/grip advice elsewhere on the page. Don't mix and match — pick a discipline per build.
Build & Upgrades (before you tune)
Drag tuning starts in the upgrade shop, not the tuning menu. The build is most of the work.
Engine swap.
Most stock motors aren't viable for serious drag. Pick a swap with high power potential that matches your target class. For fastest times overall, AWD swaps are generally quicker off the line.
Drivetrain.
AWD = easier, faster launches. RWD = more skill required but lighter and authentic to many builds. Pick based on whether you want pace or character.
Power.
Max out engine upgrades to the limit of your target class.
Suspension.
Rally suspension
is usually a solid starting point for drag — despite the name, it works well in most cases, though not always. Try it first and swap if it doesn't suit the build.
Sway bars.
Install both front and rear.
Weight.
Reduce weight as aggressively as the class allows.
Skip bracing
— it adds weight for handling benefits you don't need on a straight line.
Race brakes
are worth fitting here: they're lighter than stock, and on a straight line you don't need the stopping power, so the weight saving is the real win. A
lighter bonnet/hood
also shaves a few kg — swap it where one's available.
Drivetrain parts.
Best clutch, best driveshaft. For transmission, the 4-speed drift box is easier to tune since it has fewer gears, but any race transmission lets you shift without clutching in.
Differential:
any two-way adjustable diff — the base options behave nearly identically in-game.
Aero.
Removing rear wings gives a tiny advantage. If you're not chasing the absolute best time, keep what looks right.
Wheels.
Check the weight before installing.
Wheel weight matters more than most people realize — go for the lightest set you can find, kept at a small diameter.
Tires.
Drag compound, widest rear, skinniest front.
Budget tip:
Engine swaps are usually the most expensive single upgrade. If credits are tight, picking a cheaper swap is the easiest place to save.
Base Drag Tune
These are starting values — gear ratios get refined on the strip afterward.
Setting
Front
Rear
Tire pressure
Max
Min
Camber
Slight negative
Slight positive
Toe
0.0°
0.0°
Caster
Max
Max
Anti-roll bars
Stiff
Stiff
Springs
Soft
Soft
Ride height
Max
Max
Damping — bump
Stiff
Soft
Damping — rebound
Soft
Stiff
Aero
Minimum (or removed)
Minimum (or removed)
Brakes
Don't matter — leave default
Differential — acceleration
~85%
Differential — deceleration
Doesn't matter
The damping pattern (stiff front bump + stiff rear rebound, soft on the opposite corners) keeps the rear of the car planted under launch. This is the opposite of a typical circuit damper setup.
Initial Gear Ratios
Before the first run, just get the graph filled out:
Drag top gear all the way to the right of the gear-ratio graph.
Bring every lower gear up to meet it so the curve looks evenly distributed.
That's your starting point. The strip does the rest of the tuning.
Fine-Tuning on the Strip
Iterative process. Change one thing, run the strip, compare time.
Tune 1st gear for the launch.
If the car
bogs
off the line → shorten 1st gear (smaller increments — adjustments of ~5 ticks are often already too much).
If the car
spins helplessly
→ lengthen 1st gear back.
Goal: leaves hard with controllable wheelspin, builds into the powerband immediately.
Tune 2nd and 3rd for the rest of the quarter.
Watch your RPMs as you cross the finish line.
If you're not at the top of 3rd as you cross → shorten 2nd and 3rd until you are.
Why stop at 3rd? Leaving 4th alone keeps the car usable on longer straights and roll races without retuning.
Small changes only. A jump of 5 on the gear slider can flip a perfect launch into pure wheelspin. Make one change, run, compare, repeat.
Drift Tuning
Another discipline that inverts the grip rules. The goal is a predictable, controllable slide — not a fast lap.
Heads up:
Like drag, most of this contradicts the circuit/grip advice elsewhere on the page. Drifting deliberately reduces rear grip and softens the chassis. Pick a discipline per build — don't mix and match.
The one rule:
Drifting is mostly personal preference. The values below are reliable starting points, not laws. Build it, drive it, change one thing, drive it again. Your feel for the car decides the final numbers.
Picking a Car
The drivetrain and engine layout matter more than the model. Make it easy on yourself first, get fancy later.
Layout.
Front-engine, rear-wheel drive is the most predictable and the easiest to learn on. Mid-engine and AWD can absolutely drift, but they're harder to control when starting out.
Engine character.
Pick a swap (or stock motor) where horsepower and torque are
roughly similar
. A peaky engine with far more
hp
than torque, or one with a huge spike, feels snatchy and unpredictable. Smooth, flat delivery = a car that's easy to hold sideways.
Power level.
Entirely your call. A chill cruiser can sit around
700
-
800
hp
; serious builds run more. Less power is easier to learn on. Match your tire width to the power (more below).
Build & Upgrades (before you tune)
Like drag, a lot of the work is in the upgrade shop. Build backwards — start from the engine, since it dictates everything else.
Engine / aspiration.
Swap or keep stock to hit your target power with a smooth curve. Big single turbos make the most power but add
turbo lag
— that flat-then-spike delivery makes the car less stable. Twin-turbo, supercharger, or natural aspiration are more predictable. If you do run turbos,
anti-lag
smooths out the spike (and shoots flames).
Drivetrain swap.
Rear-wheel drive.
Body kit & aero.
Pure aesthetics — they don't affect drifting. Run whatever looks good, wing or no wing.
Tires (compound).
See the trade-off below.
Tire width.
Scales with power. Mid-power (~
700
hp
) sits comfortably around 245–285 front, 265–295 rear. More power → wider rears for grip; very low power → thinner for easier wheelspin. A square setup (same front/rear) is fine too.
Wheels.
Lighter is marginally better; size and style are aesthetic. Pick what looks right.
Transmission.
A race 6-speed is the easy recommendation. The dedicated 4-speed drift box is fewer gears to tune but isn't essential — skip it unless you're try-harding.
Driveline.
Max clutch and driveshaft.
Differential.
Install the
drift differential
.
Platform & handling.
Max brakes.
Drift springs & dampers
(slams the car and dials in camber automatically). Install front and rear anti-roll bars. Roll cage can subtly change grip in odd ways — most people leave it near stock. Run full weight reduction for agility.
Engine upgrades.
Max to your target power. Watch the
camshaft
— maxing it spikes
hp
without much torque, which hurts that smooth delivery. Watch turbos for the same reason.
Tire compound — two schools of thought:
Drift compound (easy default):
Forza's purpose-built drift tire. The most beginner-friendly, balanced starting point.
Least-grip (advanced):
Counterintuitively, a
less
grippy tire breaks loose more easily and is preferred by many experienced drifters. The Snow compound has less grip than Drift, and on some older cars the
stock
compound has even less grip than Snow. The rule: fit the lowest-grip tire available — usually Snow, occasionally stock. Check the grip rating before committing.
Base Drift Tune
Starting values. Gears get refined on the road afterward (see below). This is a RWD setup.
Setting
Front
Rear
Tire pressure
Leave stock-ish
Lower (toward min) for less rear grip
Camber
Full negative (−5°)
Slight negative (−1°)
Toe
+1.0° (out)
−0.1 to −0.2° (slightly in)
Caster
Max
—
Anti-roll bars
Soft, but not fully soft (~8)
Soft, but not fully soft (~8)
Springs
Mid (e.g. ~
400
lb/in
), match front/rear
Same as front for consistency
Damping — bump
Soft (~4)
Soft (~4)
Damping — rebound
Soft (~4)
Soft (~4)
Aero
Optional — toward cornering for more front grip
Doesn't matter
Brake balance
Toward front (~70%)
—
Differential — acceleration
—
100% (locked)
Differential — deceleration
—
~10% (low)
Soft everything = predictable. The whole tune trends toward softness and low rear grip so the back end steps out smoothly and stays controllable. Formula Drift stock tunes go fully soft on bars/springs; backing off slightly (the values above) gives a more planted, forgiving car. Adjust to taste.
Why these settings
Rear tire pressure low
— shrinks rear grip so the back rotates more easily. Rear tires heat up and gain pressure as they spin, so starting low lands in a usable range.
Front camber maxed, rear pulled in
— heavy front camber keeps the front biting through big steering angles; less rear camber keeps a usable rear contact patch.
Toe out front
— makes the car turn in sharper and feel livelier. More toe-out + more negative camber = snappier, less forgiving.
Brake balance forward
— lets you brake mid-drift without snapping the rear loose, which is essential for tandems and corner adjustments.
Differential locked on accel
— both rear wheels spin together, the single biggest factor in a predictable, consistent slide. The drift diff often sets this automatically.
Final Drive on the Road
Gearing is the one thing you can't tune without driving. Do it last.
Find a long straight. Come to a dead stop in your main drifting gear (often 3rd or 4th).
Floor it and watch the RPMs as the wheels spin up.
Goal:
revs should climb to near redline but
not
bounce off the limiter in that gear.
Too short (bouncing off the limiter)? Move
final drive
slightly toward top speed.
Too tall (revs fall well short of redline)? Move
final drive
toward acceleration.
Tune the
final drive only
— adjusting it scales every gear, so the gears either side of your main one come out drift-ready automatically.
Small changes. Nudge the final drive a tick or two, run the test, compare. You're hunting for "redline but not bouncing" in your main gear — once it's there, faster corners = shift up one, slower corners = shift down one.
Data is compiled from in-game and publicly available resources.
©
2026
Forza Guide.
Fundamentals