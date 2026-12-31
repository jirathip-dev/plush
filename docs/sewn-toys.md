# Sewn toys

`plush_sewn` makes a character as one stuffed toy: a closed skin sewn from rounded pieces, in real toy
fabrics, with a stitched face and clothes cut from its own surface. A pattern is the one way to describe a toy's body.
`articulate` in `plush_loom` only places loose parts on a posed rig, with no skin; every pose, gesture, reaction, talk,
portrait and socket of `plush_loom` works on both.
The host owns its characters and outfits; this crate holds the tools, and neutral examples in its tests.

## A pattern, an outfit, a picture

```rust
use loom_render::Vec3;
use plush_sewn::pattern::{Build, Ears, Patch, Edge, Snout, Tail};
use plush_sewn::{Fabric, Fabrics, Garment, Outfit, Prop, Sewn, dye};

let fur = Fabric::SHAGGY.dyed(dye(0x8a_5a3c));
let pale = Fabric::VELVET.dyed(dye(0xe6_cfae));
let mut pattern = Build { torso: Vec3::new(0.9, 0.9, 0.8), ..Build::default() }
    .pattern(fur)
    .ears(&Ears { inner: Some(pale), ..Ears::default() })
    .snout(&Snout::default())
    .tail(&Tail::default());
pattern.weight = 0.8;
let belly = Patch::belly(&pattern, pale, [0.6, 0.6], Edge::Sewn(dye(0x3a_2a20)));
let pattern = pattern.patched([belly]);

let felt = Fabric::FELT.dyed(dye(0x3d_3a8c));
let gold = Fabric::FELT.dyed(dye(0xd9_b13c));
let outfit = Outfit::default()
    .with(Garment::robe(felt).trimmed(gold))
    .with(Garment::belt(gold))
    .bearing(Prop::tall_hat(felt, gold));

// Once: bake on any thread, then upload.
let sewn = Sewn::dressed(&pattern, &outfit);
let mut fabrics = Fabrics::default();
let toy = sewn.upload(&mut device, &mut fabrics);

// Every frame.
let palette = sewn.palette(&pose, &look);
for figure in toy.figures(&palette, instance, near) {
    scene.figure(figure);
}
```

`Sewn` holds the CPU meshes (`meshes(near)`) and is what poses the toy. `Toy` holds the device's handles; many
characters of one pattern and outfit share both. `Toy::free` gives them back.

- **Close and far.** `near` picks the close meshes with fibres, stitches and hems or the far ones, in one to three
  meshes. The close body, hair and cut clothes are baked coarser until the whole toy fits in 25 thousand triangles, and a
  toy in all twelve garments and four props does. Hanging cloth, props, stitches and the face do not get coarser, so
  only an outfit with many more of those can pass it. Spines and other loose pieces get simpler the more there are, so
  the body keeps its shape under as many as 255 on the back and 255 on the head. A far toy has typically 2 to 6
  thousand triangles. That is no limit: one in all of those has up to about 9 thousand, or 10 thousand with every
  garment in tatters. Either bends by `palette`; far away, `far_palette` settles the clothes once instead of three
  times, at about two thirds of the cost. A seated toy's skirts are laid straight over its legs without settling, so
  they cost less than a standing toy's, near or far.
- **Thin limbs.** A piece thinner than the mesh can hold is sewn just thick enough to stay whole, so a slim toy keeps
  its arms and legs far away, a little stouter than close by. A thin lock of hair is thickened too, and a
  hollow that comes within its own `blend` of that lock is then left out; any other hollow stays.
- **Long limbs.** A toy whose limbs or wings are many times longer than its body is baked on a coarser grid, close too,
  so that it still fits.
- **Cost.** A bake takes 25 to 150 ms with optimised code and uses a thread a garment. It touches no device, so a host can
  bake a party in parallel. A host with no threads gets the same toy, more slowly: see "In a web browser".
- **Clothes** go on from the skin out: a later garment lies over an earlier one, stiff or soft. Skirts and capes hang
  outside whatever is cut close to the body. Sizes are shares of the wearer. The body and inner clothes are left out
  only where whole cloth lies over them, looking straight out and at a slant, past any tear. So the toy's inside stays
  hidden under an edge that is torn, `eased` or lifted by a garment below it.
- **Do they fit?** `sewn.fit(&pose)` tells how much of the skin that the clothes should cover comes out through them, `poking`,
  or can be seen with none over it, `bare`. See [Checking a fit](#checking-a-fit).
- **Joints.** A toy has at most 256 joints and 147 of them hang cloth. Garments that hang share these, each with fewer
  folds the more there are. Past nine, the innermost do not hang and `sewn.unhung()` names them.
- **Hoods** lie close at the face and on the shoulders of any head shape, and follow the chest and arms below the neck.
- **Hanging cloth and a pose.** The cloth of a seated toy lies along its legs, and a garment as long as a robe reaches
  the floor over its feet. Close poses give close cloth: it never leaps while a toy sits down, talks or leans on its
  seat. Only its legs say that a toy sits, so a standing one's skirts keep hanging as it leans or bows.
  Folded wings turn out until they clear the cloth and its trim.
- **Patches.** A blob right of the middle has a mirrored twin; one left of it, at a negative x, is on the left alone.
- **The host's own rigid pieces** go on `sewn.sockets(&pose)`: model a piece one metre wide and it spans the
  wearer's skull, trunk, arm or paw there.
- **Walking.** `toy::Stride::of(&pattern)` fits step, lift, dip and waddle to the legs and `pattern.weight`.
  `stride.pose(&base, distance, amount)` keeps a planted foot still while the host moves the toy by `distance`.
  `toy::seated(&shape, &base, seat)` sits it on a seat, or on the floor at 0 with its paws
  on its lap.
- **Running, jumping, swimming.** `stride.run(&base, distance, amount)` is the run: feet leave the ground between
  steps, land on `Stride::run_marks()` and never slide on it. `toy::airborne(&shape, &base, climb, amount)` takes
  `climb` from 1, rising, to -1, falling. `toy::swimming(&shape, &base, [phase, speed], amount)` paddles, and swims as
  `speed` nears 1. Every `amount` blends the move in from 0 to 1, so a host can fade one into the next.
- **Getting about.** `toy::Going` does that fading. Each frame the host tells it with `toy::Moves` how far the toy has gone,
  how fast, and whether it is off the ground or in water. `going.step(&stride, &moves, dt)` goes on, alike at any frame
  rate, and `going.pose(&stride, &base, &moves)` is the toy between all its ways to move. Between a walk and a run it has
  one gait with steps of a length between theirs. `going.lands()` says whether a foot came down in the last step, for a
  sound or a print. The legs take about a third of a second to let go of a jump and two thirds to let go of a swim, and no
  foot counts as down before that. `stride.lands([from, to], runs)` says so for a host that draws a whole walk or a whole
  run itself.
  Both know a toy that goes backward, as `gone` falls.
- **Work with the hands.** `plush_loom::Arms` is the upper body at one moment. `Arms::sample(&moments, rest, progress)` goes
  through a few of them, each at a time between 0 and 1, from `rest` and back. `arms.on(&shape, &pose, leg)` puts them on
  a pose, bent over its own feet; a toy that lies keeps its legs.
- **People.** `Fabric::VINYL` is smooth moulded skin, and `pattern.human(&Human::default())` gives a head a nose,
  ears and painted eyes. `pattern.haired(Hair::short(stuff))` moulds hair over it in one piece; `Hair::bob`,
  `Hair::swept`, `.bun(..)`, `.tail(..)` and `.with(locks)` give other cuts. A lock can be flat, paired or hollow like
  any piece, but is always on the head and in the hair's own stuff. A helm or hood presses the hair down under it and a
  tall hat sits on it, so none comes through; hair outside the hat's brim keeps its shape. A bun or tail that this
  cuts off from the head is left out, even if it lies on the back.
- **Robots and other hard toys.** `Fabric::TIN` is smooth sheet metal, bare or painted: a body made of it has lids of
  tin too, and keeps its own metal far away whatever it wears. `Build { square: 1.0, .. }` makes the body and head blocks.
  `pattern.antenna(&Antenna { .. })` stands a stem with a round knob on the head: a pair, one on the crown, or one on the
  left; a `lean` over 0 leans it away from the head. Bolts, dials and ear caps are `Piece::ball(..).loose(..)`, and a
  `Form::Pin` is a stem with a knob anywhere else. A hood, helm or tall hat leaves out any antenna or pin it would meet
  or nearly touch, and no other. A tall hat rests on a block head however round its corners are.
- **Poses** made for a shape take `pattern.shape()`.

## Checking a fit

A host that sizes its own garments can test them in the poses it uses:

```rust
let fit = sewn.fit(&pose);
assert!(fit.poking < 0.02 && fit.bare < 0.03, "{fit:?}");

// For many poses, or to say how near a hem counts: made once.
let fitting = sewn.fitting(0.03);
for pose in &poses {
    let fit = fitting.fit(pose);
}
```

- **What is judged.** Skin that is under cloth on the toy at rest. Hands, a chin and all else that is bare there is bare on
  purpose. So is what lies near a hem, within 0.05 of the toy's height along the skin, or as near as `fitting` is told. `covered`
  is the share of the body that is left to judge. At 0 the other two tell nothing: a belt is all hem unless `fitting` is told 0.03.
- **A gap.** Bare skin between two garments cut close to the body, each as near as a hem counts, is taken for a gap and is `bare`
  in every pose, also beside skin that is bare on purpose. Boots too low for the trousers are found so, already at rest. A wider
  strip counts as bare on purpose, but for its middle where that is still near both hems. So a larger hem finds wider gaps.
- **What to expect.** On the test toys a whole outfit without a long skirt stays under 0.02 `poking` and 0.03 `bare` as it stands,
  walks and works. A skirt, cape or coat swings away from legs that step or sit, and shows up to 0.15 of what it covers at rest.
- **Show it a bad fit first**, such as boots too low, to see your limits fail. It judges the body alone and not how one garment
  lies on another, so trousers much too wide for the tunic over them are not found.
- **What it leaves out.** Hair, loose pieces, fibres and props are not judged, and no prop counts as cloth. Skin hidden in a fold,
  or seen only from below, is not bare. It judges the close meshes.
- **A part of the body.** `fitting.at_rest()` gives each corner of the bare body and whether it is covered at rest, to ask
  whether a garment reaches as far as it should.
- **Cost.** 0.3 to 0.6 s to make a `fitting` of a test toy in a whole outfit and 0.03 to 0.08 s a pose, on four cores of a cloud
  machine. `fit` does both each time.

## Wool, for the screen and for a film

A `Wool` is one recipe: how long, thick, curled and tufted it is, its stray hairs, the short coat under its locks and
its seed. `Fabric::LAMBSWOOL` has fine curls that stay apart, and `Fabric::BOILED` is short and felted. Two levels grow
from a recipe, and the host picks one:

| Level | Call | What it is |
| --- | --- | --- |
| app | `sewn.meshes(true)`, as for any fabric | a live coat: about one flat fibre for every fifteen of the film's |
| film | `sewn.fibres(share)` | every fibre, round and curved, in the rest pose as plain data for a path tracer; `follower.fibres` has them as a frame of a saved motion bends them |

- **Not for close shots.** The app level is made for whole toys. In extreme close-up its hairs show as flat ribbons with
  skin between them, so a shot that near takes the film level.
- **The same toy.** Both sit on the same skin with the same seed, in the same tufts, whose locks lean the same way, and
  in the same colours. For a film's fibres in a pose, see [Following a soft motion](#following-a-soft-motion).
- **The same again.** One recipe and seed give the same fibres, bit for bit, on one platform.
- **Clear of hard parts.** `clear` is how far a wool's fibres keep off the nose and off anything hard sewn on the toy,
  such as an eye, a button or metal. No fibre comes nearer than `clear` or three quarters of its root's own distance,
  whichever is less. So a short nap goes up to the part's edge, the coat grows longer evenly from there, and a fibre is
  never shorter for a root farther off. `Pile::clear` does so for any live fabric, and 0 leaves it as it grows. A film's
  round fibre keeps to this with its whole thickness. A live one is held to it by its average length, so a long one can come
  a little closer. Close by and far away, a coat keeps clear of the nose and eyes as they are drawn at that distance, and
  `sewn.surface(near)` is as tall as that coat.
- **How much a film holds.** `fibres` gives `TooMany` and grows nothing if a film would hold over `MOST_FIBRES`, about four
  million fibres and a gigabyte. A bare toy at its recipe's own density takes about a third of that. Ask for a smaller
  `share`, or grow a very large skin as several `Pelt`s.
- **A wool of the host's own** is a `Wool { clear: 0.02, ..Wool::LAMBSWOOL }` in a `Weave`, whose `pile` is `wool.pile()`.
  A number out of its range counts as the nearest in it, and one that is no number as 0. In `tint` one that is not finite
  counts as 1, and in `density` as 0. This is done before the recipe is scaled to the toy, so both levels get the same one.
  A wool without length or width grows nothing. Stray hairs or a short coat without length grow as locks.
- **Any other skin** in the rest pose grows both levels as a `Pelt`.

## Faces

One performance works on any toy: a `plush_loom::Face` in the `Look` sets the same controls everywhere, and each toy
answers in its own stitches.

```rust
use plush_loom::{Expression, Face, Gaze, Look, Sides};

let gaze = Gaze::at(point_in_the_world, &toy_place);
let face = Face {
    blink: Sides { left: 0.0, right: 1.0 },
    ..Expression::Happy.face()
};
let look = Look { face: face.looking(gaze), ..Look::default() };
let pose = gaze.followed(&pattern.rig, &pose, late);
let palette = sewn.palette(&pose, &look);
```

| Control | Values | What moves |
| --- | --- | --- |
| `gaze` | a point, and a pull from 0 to 1 | both eyes: beads and buttons slide and tip on the cloth or their felt disc, painted eyes move their iris |
| `blink` | 0 open, 0.5 half, 1 shut | both lids, which meet over the eye when it is shut |
| `wide` | -1 shut to 1 staring | the upper lid, and the eye's size |
| `squint` | 0 to 1 | the lower lid |
| `raise` | -1 to 1 | the brow, down or up the forehead |
| `knit` | -1 worried to 1 scowling | the brow's tilt |
| `open` | 0 to 1, a laugh up to 1.3 | the mouth, or a beak |
| `smile` | -1 to 1; a set face uses half | the mouth's corners |

- **How far.** `pattern.face.reach` says how far a toy's stitches answer. `Reach::default()` shows the set faces as drawn,
  `Reach::of(0.5)` is a shy toy and `Reach::of(1.3)` a bright one; its fields set each kind of control alone, and 0 never
  answers. A brow stops where the forehead turns away or the hair begins, however `raise` and
  `knit` are set, so one sewn close to either climbs and tilts less. A corner of the mouth stops where the thread
  would leave the cloth.
- **What it cannot show.** A control without its stitches does nothing: no brows, no `raise`. `sewn.unshown(&face)` names
  each such control that a face uses, and `sewn.shows(control)` answers for one.
- **Smooth.** `face.toward(other, t)` blends any two faces. A gaze fades in and out by its pull, and goes smoothly through
  the middle when the point passes behind the head.
- **Eyes lead.** The eyes look at the point whatever the head does. Turn the head with `gaze.followed(..)` and let its
  amount grow later than the gaze's pull; the eyes come back to the middle as it arrives.
- **Far away** a toy has no lids, and a painted eye no iris.

## Touching

`sewn.surface(near)` is all of a finished toy's skin, with its clothes, shoes and props, and the named places on it. loom
finds where it touches anything else: another toy, a mesh, the ground, a hard shape.

```rust
use loom_render::{Level, Vec3, touch};
use plush_sewn::pattern::Bone;
use plush_sewn::{Place, Probe};

// Once, beside the upload.
let toe = Probe::new(Bone::Foot, Vec3::ZERO, Vec3::Z);
let surface = sewn.surface(true).marked("left toe", toe.left());
let skin = surface.touchable();
let tip = surface.named(Place::Nose)?; // None for a toy without a nose.
let nose = surface.around(Place::Nose, 0.1)?;

// Every frame: the palette the toy is drawn with, and its place in the world.
let posed = skin.pose(place, &palette)?;
let end = posed.at(tip)?; // end.at and end.faces, in the world.
let met = touch(&nose.pose(place, &palette)?, &friend, reach, Level::Exact)?;
```

- **Places.** `Place::ALL` lists them: nose, cheeks, palms, soles, belly, back, ears and tail tip. Each is found from the
  pattern on the finished skin, so it follows a change of proportions, pattern, clothes or shoes. A toy without that part
  does not have the place, and `named` gives `None`: a robot has no nose, and a toy with no foot sewn on has no sole. A part
  that is all inside the body does not count, nor does it move the place of a part that shows, and each side goes by its own
  pieces: a foot with `pair` off is no left sole. An ear that folds or a tail that curls is named at the end of its last piece
  and not at the bend; an end buried in the body is the nearest skin of that ear or tail. A beak or snout without a nose counts
  as one, and a toy with no blush has its cheeks where the blush would be. A belly, back or other side that something hides is
  the nearest skin around it on that same side, or not there if none is left: a belly under a low head is never the back. Left
  and right are those of `arm_l` and `arm_r`.
- **A place of the host's own** is a `Probe`: a bone, a point under the skin in that bone's space, as for a `Piece`, and a
  way out. It finds the outermost skin or clothing of that limb there: the toe of a shoe, a sewn-on button. It names no joint.
  Each `Bone::Ear` is a limb of its own: a probe of one stops at neither the scalp nor the other ear, and one of the head at
  neither ear.
  Props are part of the surface but no probe stops at one, so a shield is not taken for the palm behind it.
- **A patch.** `around(place, radius)` is only the skin near a place and of its limb. Use it to ask whether the *nose* touches,
  as with whole toys the knees may be nearer. `radius` is in metres on the toy at rest, and the place itself is in the patch
  however small it is. What is held is not: a palm behind a shield does not touch what only the shield meets.
- **Space.** What `pose` takes is the toy's place in the world, so points, directions and gaps are in the world, in metres.
  With `Mat4::IDENTITY` they are in the toy's own space, the one its `palette` and `sockets` are in. A direction is one long
  and points out of the toy.
- **The final palette.** `pose` takes the palette as the host draws it, with whatever the host changed in it.
  `skin.drawn(&scene, instance, &palette)` takes loom's own sway into account too.
- **Fibres.** A place lies on the skin and leaves loose fibres out. `touch` tells both apart: `met.skin` is between the skins,
  `met.tips` between the ends of the fibres, or `None` if both are bare. The ends are those of middling fibres. A toy of
  several fabrics is taken to a twentieth of its longest pile, and pile shorter than that is left out. Cloth on
  which no fibre grows, as with a `density` of 0, counts as bare. Round a hard part, fibres
  with a `clear` count as short as they are drawn.
- **Skins that cross.** A toy's skin has open edges, at a hem or under a sewn-on nose, so loom takes it for a sheet with no
  inside. The gap falls to 0 as two skins meet and stays there while they cross; it does not go below. Compare it with a
  tenth of a millimetre and not with 0, as rounding leaves it a trace above. To see how far one place has gone past another, use
  `(theirs.at - mine.at).dot(mine.faces)`.
- **A host's own rigid piece** on a socket is not in the surface. Make it a `Touchable::mesh` and pose it at that socket.

| | Film | Live |
| --- | --- | --- |
| Surface | `surface(true)`: the close mesh, to the last bits of an `f32` | `surface(false)`: the far mesh |
| Level | `Level::Exact` | `Level::LIVE`, within 5 mm more |
| A place is off the close mesh by | nothing | less than 3% of the toy's height, most often under 1%; under 5% for a side that is hidden |
| `touchable()`, once | 11 to 60 ms | 2 to 11 ms |
| A pose of the whole toy | 0.6 to 2.1 ms | 0.1 to 0.5 ms |
| A pose of a patch | under 0.03 ms | under 0.01 ms |
| `touch` of two whole toys | up to 2 ms | up to 0.5 ms |

Distances are of the test toys, bare and in every test outfit. Times are of the release build on an Apple silicon Mac mini, which was busy, on 2026-12-28, the fastest of several runs. Nothing is baked
again for a pose and nothing is read back from the GPU.

**The sound of a touch.** Ask for the gap once a frame. The touch lies between the last frame over a tenth of a millimetre and
the first one under it; a film can halve that step a few times, as any time can be posed. Use `tips` for the first brush of fur
and `skin` for the bump. How fast the gap closed just before tells how loud it is, and `posed.after(&before, seconds)` gives
each place its own speed in `moves`. A touch ends when the gap is over that tenth again. Which sound to play is the host's.

`cargo run -p plush-sewn --example contact` prints it all for a standing toy and a seated one: the distance between their noses
through approach, touch and parting, then between a furry foot and a boot, and the time of each sound.

## Following a soft motion

A film poses the acting by hand, runs the physics once and saves what it did. The toy then follows the file: a hand on a
belly, a nose on a cheek, a sole on the floor. `SoftMotion` in `plushspec` is that file, `.motion.json`; `spec/BODY.md` tells
what is in it. Each frame is whole by itself, so frames are read alone and in any order.

```rust
use plushspec::SoftMotion;

// Once: cut the toy up for this motion, and upload the cuts beside it.
let motion = SoftMotion::from_json_str(&text)?;
let follower = sewn.follower(&motion, true);
let patches = follower.upload(&mut device, &toy);

// Every frame, in any order.
let bent = follower.bent(&sewn, frame, &pose, &look);
let dressed = patches.figures(&toy, &bent, at);
```

- **What follows.** Skin, clothes and trim go with the dent under them. An eye with its lids, a nose, a button and any other
  stiff part keeps its shape and goes along whole with the skin it is sewn on: moved, tilted and twisted as that skin is, by the
  turn that fits all the places it is sewn on at best. Seams stay shut.
- **No pressure, no change.** A frame that says nothing draws the very figures of `toy.figures`, bit for bit.
- **Ears and tail** come late by the frame's `late`, from where the pose has them. What `loose.late` finds turned as the pose has
  it, but for rounding, changes no bit of the pose.
- **Fibres** lie flat in a frame's `marks`, and are darker and drawn together where those are wet. `Marks` lets them rise and
  dry slowly. `toy::worn` turns the marks of a frame into loom's `Worn` for *any* figure with fibres, so moss or a carpet takes
  the same ones. A figure takes 256 marks. Of more, `worn` gives the strongest, to the live toy and to a film's fibres alike.
- **A path tracer** takes `follower.vertices` as the skin, and `follower.fibres(&sewn, &bent, share)` as the film's fibres on
  it, posed, bent, pressed and wet.
- **Touching.** `surface.touchable().bent(place, &follower.vertices(&sewn, &bent))` meets the skin as it is dented.
  Take both with the same `near`. It is for the whole toy: a part from `around` has fewer vertices, and its `bent` gives `None`.
  Every place is where it is drawn. Only where two fabrics meet, `faces` is that of one fabric there and not the mean of both.
- **What it costs.** 11 to 32 ms to make a follower of a test toy and 2 to 9 ms a frame, on four cores of a cloud machine.
  Only the meshes that some frame dents are drawn in cuts, of 240 joints each. A cut has 16 joints more that pull nothing in
  sight: loom thins fibres by the box and the size of what a mesh's joints pull, and they make both those of the whole mesh.

**Writing one down.** `sewn.recorder(id, seconds, grain)` lists the `places` that the file can tell of. Bind each to a soft body
of `loom-physics` once, and give every frame where they went. `tests/sewn/pressed.rs` does all of it in one file. What to know:

- **Two bodies.** Run a second world with the same body and nothing to touch it. The recorder writes only the difference, so what
  comes from the coarseness of the body leaves no dent. A `grain` of 0.035 of the toy's height is fine enough for a finger.
  `recorder` refuses `seconds` or a `grain` that is not over 0, and a `grain` so fine that the file could not tell of the whole toy.
- **Lead the body** along the pose with `world.lead` and `sewn.carried`. A led body meets only `Kind::Free` pieces, so what
  presses it is a heavy free piece whose velocity the host sets at every step.
- **Marks.** After *every* step, give `recorder.marks` what `world.presses()` tells, each at `sewn.rests(&palette, at)` with the
  palette of that step. Loom tells of its last step alone, so a host that asks once a frame misses a touch that ends before the frame does.
- **Ears and tail** hang from `sewn.loose(&pose, &look)`. A `Hold::Ball` only rubs and pulls nothing back, so the host adds the
  spring itself; `tests/sewn/swings.rs` shows one. `loose.late(now)` is what the frame takes.

**Limits.** A dent is told on the toy at rest. Two parts that touch at rest, such as an arm against the belly, share the grid
between them, and a dent in one reaches the other there. A mark does the same. A file may move a place by any finite number, but the
toy is drawn no further than 100 km off along each axis, so that every vertex and joint stays a number and can be touched.

## Meeting

The author sets a rough pose and the time; `sewn.finished(..)` bends the last little way, so that a palm is really on a leaf.

```rust
use plush_sewn::{Place, When};

// Once: the close surface, for a live game too.
let surface = sewn.surface(true);
let palm = surface.contact(Place::RightPalm)?; // None for a toy without one.

// Every frame: where the other place is now, from loom or from anywhere else.
let leaf = leaf.pose(leaf_place, &[])?.at(middle)?;
let when = When::new(2.0, 1.5, 0.4); // Arrives at 2 s, holds for 1.5 s, with 0.4 s to come and to let go.
let done = sewn.finished(&pose, &look, place, &[palm.meets(leaf.at, when)], seconds);
let palette = sewn.palette(&done.pose, &look);
```

- **What meets.** Any named place of the toy, or a `Probe` of the host's own under `marked`, comes to any point of the world:
  the `at` of a posed loom spot on another toy, a mesh or the ground, or a plain point. Ask for several at once, each with its own time,
  such as two hands on one tool. Turn the tool, and give each hand its own place on it every frame.
- **Who bends.** A small bend that gets there, shared by the arm or leg, the body and the head. The body leans, and the hips
  of a standing toy sink a little over feet that stay: the `sole` keeps its place on the ground, also when a place on the torso right
  by a hip is asked for. Only a place on the leg itself lifts its foot. A leg set aside turns its foot
  as the knee bends, so the hips stop where a foot would turn on its sole by about 3 degrees, and a toy with its legs apart sinks less.
  One that sits, on a seat of any height and with its feet ahead or tucked under it, or lies does not sink: its legs tell, with the feet
  well ahead or the hips below three quarters of a leg over an ankle. A deep crouch counts as sitting too. A leg within about a tenth of a
  degree of straight, or bent backwards, may keep the hips where they are. A joint that no meeting
  needs keeps the author's bits, and only angles and the height of the hips change, so nothing stretches.
- **Limits.** Elbows and knees do not bend backwards, and every other joint has a range too. A joint that the author has bent
  past it may stay there, but goes no further. One with a broken number, or of a leg without length, stays as it is.
- **Out of reach.** The toy goes as near as its joints let it. `done.met` tells for each meeting, in the order asked, where the place is `at`
  in the world, and its `gap` in metres. While `amount` is 1, a gap over a tenth of a millimetre means that it cannot reach: bring the
  toy nearer, or change the rough pose. Do not leave a goal so far off. When it lies on the far side of a joint, both ends of that joint's range may
  be as near, and a small move of the goal then swings the toy from one to the other.
- **Several at once.** Places that some pose brings together may be missed on the straight way there, as two on the body and head often are.
  Then the toy tries other leans, rolls, turns and tail bends, and takes the pose nearest to where it was stuck of those that meet. That may be another pose than the one you had in mind.
- **Goals that move.** The toy comes to a goal in many small steps, each the least bend from the one before, so a goal that moves a little
  moves the toy a little. It bends somewhat more than the very least, which would swing the toy from one side to the other. Two limits are left.
  With the body leaning as far as it goes, the toy may move a hundred times as far as the goal. And two poses far apart may both meet a goal, mostly where
  a tail points nearly along the line that the body rolls about: as the goal passes there, the toy swings from one to the other. On 870 random
  paths that a pose can follow, for four toys with up to three places held, the toy swung over 4 mm like this 61 times, all but twice with a tail tip.
  In a film, look at a held tail tip whose goal moves.
- **One after another.** When a second place comes while the first is held, the toy goes from the one pose to the other along poses that keep
  the first where it is. Pass both meetings from the first frame to the last, each with its own `When`: a place that is alone at first then
  settles on the side that the other will need, if its own least bend has no way there. Where there is no way at all without
  letting go, the held place slips a little instead of a jump, and its `gap` tells. A goal or a rough pose that moves until two places can no longer both be met
  may still swing the toy to another pose.
- **Hanging cloth.** A place on a skirt, a cape or a wing under one is brought there by the body, as the cloth really falls in each pose tried.
  Legs do not push it while the feet stand. Cloth folds, so a few goals that a pose could reach are missed by a little more than a tenth of a
  millimetre: 1 of 120 random ones on a gown, by 0.14 mm. More than one pose may bring a hem to the same point.
- **Timing.** Before `start` and after `end` the pose is the author's own, bit for bit. Between, the bend is laid over the author's
  motion of that moment, so the rough pose may go on moving and the clock is never changed. Set the four times of a `When` alone for an uneven
  ease; a `start` after `arrive` or an `end` before `leave` eases nothing, and the pose stays the author's own outside the two.
  A `leave` before `arrive` never meets, and nor does a hold below 0, however small.
  Set `end: f32::INFINITY` alone to never let go, or `start: f32::NEG_INFINITY` to be there from the first.
- **Live and in film.** Nothing is kept between two calls: one moment has one pose, at any frame rate and in any order. Take the
  `contact` from `surface(true)` in both, as the far surface has its places a little off.
- **What it leaves to the author.** Only the two places meet. The rough pose decides which way the palm faces, and the toy does not look out for
  what is between it and the goal. A place lies on the skin, so fur goes into what it meets: to touch with the tips, give a point
  that far off along the `faces` of the other place.
- **Cost.** 0.4 ms of one core a frame for one place, 0.5 ms for two, 0.9 ms for one with the legs apart, and 2.5 ms for two that are out of reach.
  While a meeting eases it may take twice that. Places that are met only on another way, or that are out of reach by less than a tenth of an
  arm, take 5 to 15 ms. Two meetings that overlap at different times take about 2.5 ms from the start of the first to the end of the last, and up to 20 ms
  where the way is hard to find, as for a tail tip and an ear; three take about 12 ms.
  A place on hanging cloth lets the cloth settle for every try: 2 to 7 ms for a small move of a hem, and about 100 ms for a hard or an
  unreachable one, and 30 to 200 ms with a hand that comes at another time, which is for film and not for a live game. The release build on the same Mac mini, the fastest of several runs, on 2026-12-28.

`SEWN_OUT=<folder> cargo run -p plush-sewn --example pictures -- meets` draws two of them as posed and as finished: a furry toy's palm
under a leaf, and both hands of a tin robot on one tool.

## In a web browser

The crate builds for `wasm32-unknown-unknown`, where `Sewn::dressed` bakes on the caller's own thread: a page has no other
to give. It would hold the page still for the whole bake, so take one of these ways:

- **In steps.** `Baking` does one piece of the work a call and gives the same toy. Take a step a frame, or a few:

  ```rust
  let mut baking = Baking::new(&pattern, &outfit);
  while baking.step() {
      // Give the page its turn here: wait for the next frame or a timeout.
  }
  let sewn = baking.finish();
  ```

- **In a worker.** Run the wasm in a web worker and call `Sewn::dressed` there. A worker has its own memory, so the `Sewn`
  stays in it: send the page the bytes of `meshes(near)` once, and of `palette` each frame.

Times of the release build in headless Chrome 153 on an Apple silicon Mac mini on 2026-12-25, the fastest of 6 rounds. The Mac
was busy with other work (a load of about 60), so an idle one is likely faster. "Dressed" is in the test outfit `plate`:
seven garments and two props.

| Toy | Bare, at one go | Longest of 9 steps | Dressed, at one go | Steps | Longest step |
| --- | --- | --- | --- | --- | --- |
| shaggy | 61 ms | 29 ms | 329 ms | 23 | 41 ms |
| velvet | 81 ms | 40 ms | 312 ms | 23 | 37 ms |
| knitted | 84 ms | 31 ms | 499 ms | 32 | 34 ms |
| wide | 200 ms | 131 ms | 922 ms | 41 | 118 ms |
| winged | 106 ms | 53 ms | 335 ms | 23 | 50 ms |
| spiny | 77 ms | 32 ms | 707 ms | 32 | 54 ms |

A worker takes about as long: 72 to 213 ms bare and 322 to 839 ms dressed. The dressed toys take more steps the more often
the close mesh is baked again to fit its budget. The longest step is one that meshes
or sews the whole body, which is not cut up further, so a host that must not miss a frame bakes in a worker.

To measure again, on any browser of this host:

```bash
cargo build --release -p plush-sewn --example browser --target wasm32-unknown-unknown
node crates/plush-sewn/examples/browser/serve.mjs target/wasm32-unknown-unknown/release/examples/browser.wasm
# Open http://127.0.0.1:8116/page.html?rounds=6, or ?rounds=6&worker. The page and the terminal show the times.
```

The gate `local/web` (`.gatekeeper/web`) bakes the same toys in wasm under `node` and fails if a mesh has other counts than on
the host. Drawing in a browser waits for `loom` to run through WebGPU.

## Where things live

Arrows run one way, and nothing below knows what is above it.

| Folder | Job |
| --- | --- |
| `pattern/` | plain data: the build, the pieces on it, patches, face marks |
| `stuff/` | the fabrics in one table, and the recipes of the wools |
| `form/` | the pattern as a surface with joints and pulls |
| `needle/` | cutting, yarn direction, thread, small lathed parts |
| `fleece/` | growing a fabric's fibres, live or for a film |
| `face/`, `doll/` | the bare body and its face |
| `cloth/` | the garments in one table, where each ends, and the hanging cloth |
| `hard/` | rigid pieces, one a file |
| `toy/` | baking, posing, drawing, walking, judging a fit, touching, following a saved motion, meeting |

## Adding one

| To add | Write | And one line in |
| --- | --- | --- |
| a garment | an entry in `cloth/cuts.rs`, and where it ends in `cloth/ends.rs` | none |
| a fabric | a `Fabric` constant in `stuff/fabrics.rs` | none |
| a rigid piece | `hard/<name>.rs`: how it is sewn | its line in `props!` in `hard/made.rs`, `hard/mod.rs` |
| a pattern or outfit | a value in the host, or a neutral one in `tests/sewn/toys/` or `tests/sewn/outfits/` | that folder's `mod.rs` |

A `mod` line goes in sorted place. The gate's list of public files names these folders, not their files, so no
other file changes: a garment, fabric or
rigid piece is a value that carries its own shape and rules, and no list of kinds is matched anywhere.

## Looking at them

`SEWN_OUT=<folder> cargo run -p plush-sewn --example pictures -- <words>` draws the test patterns offscreen: turned
around bare and in each outfit, their faces, a set of motions, and all together. Words pick pictures by name:
`robot-acts` is one toy through the face controls, once as it is and once shy. `presses` is a ball put to a belly, a nose, a
cheek and a sole by loom's physics, before, during and after. The word `cost` measures what a group
costs to draw and pose, part by part.
