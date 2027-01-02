# Fast-math and Rust: examples from the play simulation

Until 1 January 2027, EDGE was compiled with GCC's `-ffast-math`, and the recordings in `tests/gameplay/` depended on it. Rust has no such option, so it was removed and the recordings were made again. *Present recordings* in this document are the old ones.
This document shows what the option does to the simulation, and what the same code does in Rust. For the consequences, see [rust-migration.md](rust-migration.md#floating-point).

## In short

- `-ffast-math` lets the compiler treat floats as real numbers: `(a + b) - c` may become `(a - c) + b`, and `x / 1.4` may become `x * (1 / 1.4)`. Both are correct in mathematics, but floats are rounded after every step, so the last bit can change.
- One bit is enough. The gameplay tests compare exact bits, and the error spreads from positions to collisions, to decisions, to the number of `P_Random` calls.
- **Plain Rust gives the same bits as C++ without `-ffast-math`.** In the tests for examples 1 to 3, not one result in a million differed.

Compared with a standard build, the number of floating-point instructions changes in 25 functions of the four sensitive files:

| File | Functions |
|---|---|
| `p_map.cc` | `PTR_AimTraverse`, `PTR_ShootTraverse`, `PIT_RadiusAttack`, `P_AimLineAttack`, `DoMapTargetAutoAim`, `P_SlideMove`, `P_CheckSolidSectorMove` |
| `p_action.cc` | `P_DoAttack`, `DoLaunchProjectile`, `P_MissileContact`, `P_BulletContact`, `P_SlammedIntoObject`, `P_ActFaceTarget`, `P_ActEffectTracker`, `P_ActDamageExplosion`, `P_ActThrust`, `P_ActDropItem`, `P_ActStandardChase`, `P_ActTurnRandom`, `P_ActDLightRandom` |
| `p_user.cc` | `P_PlayerThink`, `P_PlayerJump`, `CalcHeight`, `P_UpdatePowerups` |
| `p_blockmap.cc` | `P_PathTraverse` |

## Example 1: division becomes multiplication

`P_PlayerJump` in `p_user.cc`:

```cpp
pl->mo->mom.z += pl->mo->info->jumpheight / 1.4f;
```

| Standard | With `-ffast-math` |
|---|---|
| `divss` (divide by 1.4) | `mulss` (multiply by 1/1.4, rounded beforehand) |

1/1.4 has no exact float value, so there are two roundings instead of one. The player's jump height in `things.ddf` is 10, and that value is affected:

| | Result | Bits |
|---|---|---|
| `10 / 1.4` | 7.142857 | `40e49249` |
| `10 * (1 / 1.4)` | one bit higher | `40e4924a` |

So every jump starts with a different `mom.z`. For random heights from 1 to 20, 8.5% of the results differ.

```rust
// The same as standard C++. Use this.
mo.mom.z += info.jumpheight / 1.4;

// The same as GCC with -ffast-math, written by hand.
mo.mom.z += info.jumpheight * (1.0 / 1.4_f32);
```

`P_AimLineAttack` does the same with `(vertslope * 256.0f + 100.0f) / 160.0f`, where 20% of random slopes differ. Division by 2, 8 or 32 is safe, because the reciprocal of a power of two is exact.

## Example 2: a sum in a different order

`PTR_AimTraverse` in `p_map.cc` decides whether a monster is in the line of fire:

```cpp
float thingtopslope = (mo->z + mo->height - aim_I.start_z) / dist;
...
float thingbottomslope = (mo->z - aim_I.start_z) / dist;
```

With `-ffast-math`, GCC calculates `mo->z - aim_I.start_z` once and uses it for both lines, which saves a subtraction:

```cpp
float t = mo->z - aim_I.start_z;
float thingtopslope    = (t + mo->height) / dist;
float thingbottomslope = t / dist;
```

For `z = 101.59484`, `height = 56`, `start_z = 223.197`, `dist = 101.27811`:

| | `thingtopslope` | Bits |
|---|---|---|
| As written | -0.64774275 | `bf25d278` |
| Rearranged | -0.6477428 | `bf25d279` |

The result differs for 15% of random positions. The next line is `if (thingtopslope < aim_I.bottomslope) return true;`. When the two values are almost equal, one version hits the monster and the other misses it.

With whole-number positions the sums are exact and nothing changes. That is why a game can run for hundreds of tics before the first difference appears.

```rust
// Rust calculates strictly from left to right, like standard C++.
let top = (mo.z + mo.height - aim.start_z) / dist;
let bottom = (mo.z - aim.start_z) / dist;
```

## Example 3: the same formula, compiled in two ways

`PIT_RadiusAttack` in `p_map.cc` measures the distance to an explosion. `MO_MIDZ(mo)` is `mo->z + mo->height / 2`:

```cpp
dz = (float)fabs(MO_MIDZ(thing) - MO_MIDZ(bomb_I.spot));
...
dist = MAX(dist, dz - thing->height/2);
```

I compiled this formula inside the original function and also alone, with the same compiler and flags:

| | Order of calculation |
|---|---|
| As written | `(z1 + h1/2) - (z2 + h2/2)` |
| Inside `PIT_RadiusAttack` | `(z1 - h2/2) + (h1/2 - z2)` |
| In a small function of its own | `(z1 - z2) + (h1/2 - h2/2)` |

For `z1 = 42.15528`, `h1 = 56`, `z2 = -250.58934`, `h2 = 17.93352`, the final distance is 283.77786 (`438de391`) as written and 283.7779 (`438de392`) with the order from `PIT_RadiusAttack`. That order changes 29% of random cases.

This is the main reason why the present recordings are a poor reference. The result depends on the code around the formula, not only on the formula. Moving a line, inlining a function or updating GCC can change the game.

```rust
let mid = |z: f32, height: f32| z + height / 2.0;
let dz = (mid(thing.z, thing.height) - mid(spot.z, spot.height)).abs();
let dist = dist.max(dz - thing.height / 2.0);
```

(`f32::max` and the `MAX` macro treat NaN differently. That does not matter here, but it does where a NaN is possible.)

## Example 4: an approximation that depends on the CPU

`MovePlayer` in `p_user.cc`, for swimming and flying. In the compiled code it is part of `P_PlayerThink`:

```cpp
float hyp = (float)sqrt((double)(1.0f + slope * slope));

eh = 1.0f  / hyp;
ev = slope / hyp;
```

With `-ffast-math`, GCC uses neither a square root nor a division. It takes the CPU's quick estimate of `1/sqrt(x)` (`rsqrtss`) and improves it once:

```cpp
e  = rsqrtss(x);                            // about 12 correct bits
eh = (e * x * e - 3.0f) * (e * -0.5f);      // about 23 correct bits
```

Looking straight ahead, `slope` is 0 and the exact answer is 1:

| | `eh` | Bits |
|---|---|---|
| As written | 1.0 | `3f800000` |
| With `-ffast-math` on this computer | 0.99999994 | `3f7fffff` |

More than half of all random slopes (56%) give a different result.

The estimate itself is not fully defined. Intel and AMD only promise a maximum error, and their processors return different values. **A recording that includes swimming or flying may therefore fail on another computer with the same program.** Estimate instructions of this kind also appear in `p_spec.cc` and `p_forces.cc`. On ARM, as in current Macs, the instruction does not exist in this form.

```rust
let hyp = f64::from(1.0 + slope * slope).sqrt() as f32;
let eh = 1.0 / hyp;
let ev = slope / hyp;
```

`sqrt` and division are exactly defined, so this gives the same bits on every CPU.

## Example 5: momentum that never reaches zero

This one is not about calculation order. Linking with `-ffast-math` also makes the CPU replace extremely small numbers (below about 1.2e-38) by zero, which is called flush-to-zero.

`P_XYMovement` in `p_mobj.cc` slows objects down on every tic:

```cpp
mo->mom.x *= props->friction;      // 0.9063 by default
```

Players are stopped below `STOPSPEED`. Other objects are not, so their momentum only shrinks. Starting at 1.0:

| Tic | Flush-to-zero | Standard |
|---:|---|---|
| 887 | Tiny, but normal | The same |
| 888 | **0** | 1.14e-38 |
| 1,033 and later | 0 | **7e-45 for ever**, because the result is rounded back to the same number |

`P_MobjThinker` calls `P_XYMovement` while `mom.x != 0 || mom.y != 0`. With flush-to-zero an object comes to rest after about 25 seconds. Without it, the object is moved by practically nothing on every tic for the rest of the level.

**This is now fixed in C++.** After applying friction, `P_XYMovement` replaces such numbers by zero itself:

```cpp
if (fabs(mo->mom.x) < FLT_MIN)
	mo->mom.x = copysignf(0.0f, mo->mom.x);

if (fabs(mo->mom.y) < FLT_MIN)
	mo->mom.y = copysignf(0.0f, mo->mom.y);
```

- **Why `FLT_MIN`?** Where the momentum gets stuck depends on the friction: 7e-45 for 0.9063, and 7e-44 for the drag of 0.99 in the air. No friction below 1 can hold a number above `FLT_MIN`, and flush-to-zero has the same limit.
- **Why `copysignf`?** Flush-to-zero turns a very small negative number into `-0.0`. The game treats it like `0.0`, but the checksums compare bits. With a plain `= 0`, all four gameplay tests failed.

Results of the four gameplay tests:

| Comparison | Before the fix | After the fix |
|---|---|---|
| Normal build with the present recordings | 4 of 4 the same | 4 of 4 the same |
| Standard floating point, with and without flush-to-zero | All 4 differ, first at tics 1,065 to 1,796 | 4 of 4 the same |

So the stuck momentum was the only reason why flush-to-zero mattered in these tests. `P_ZMovement` reduces `mom.z` in the same way and has the same fix, for objects that float in the air.

Rust gives no guarantees if a program switches flush-to-zero on. The port therefore needs the same lines:

```rust
mo.mom.x *= props.friction;
if mo.mom.x.abs() < f32::MIN_POSITIVE {
    mo.mom.x = 0.0_f32.copysign(mo.mom.x);
}
```

## What about `algebraic_add` and the others?

Since version 1.98, Rust has methods that allow the same freedom for single calculations:

```rust
let speed = info.jumpheight.algebraic_div(1.4);
```

They do not solve the problem, because they allow a rearrangement without saying which one. Compared with GCC's version of the same small functions, in a million random cases:

| Formula | Different from GCC with `-ffast-math` |
|---|---:|
| Example 1, `jumpheight / 1.4` | 0 |
| Example 3, distance to an explosion (compiled alone) | 16,356 |

The first matches only because both compilers happen to choose the same multiplication. This may change with any new version of Rust.

They are useful where exact results do not matter, such as mixing sound:

```rust
fn volume_sum(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |sum, s| sum.algebraic_add(*s))   // may use vector instructions
}
```

## Rules for porting the simulation

1. Remove `-ffast-math` from C++ and record the reference files again **before** porting.
2. Write each formula in the same order as in C++. Do not simplify, and do not combine common parts.
3. Keep `float` and `double` where C++ has them. `6.0` in C++ is a `double`, `6.0f` is not. For example, `bob_z *= (6 - player->jumpwait) / 6.0;` becomes:

   ```rust
   bob_z = (f64::from(bob_z) * (f64::from(6 - player.jumpwait) / 6.0)) as f32;
   ```
4. Do not use `algebraic_*`, `mul_add` or estimate instructions in the simulation.
5. Compare results with `to_bits()`, not with `==` or a tolerance.

## How this was measured

GCC 16.2.1 and Rust 1.100.1 on an Intel Core i5-10210U. The machine code comes from the project's own files, compiled with `-O2` and the flags in `build.rs`, with and without `-ffast-math`. *Random* means a million values from a realistic range, such as heights from -256 to 256. The percentages show how often a formula is affected, not how often this happens in a real game.

The rearranged forms in examples 2 to 4 were read from the machine code and then calculated in Rust.
