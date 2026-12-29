> **Amendment (2026-12-19 — Pure Rust + `wgpu`):** `plush-msl`, `plush-ffi`, and the Swift/Metal `PlushKit` (`Sources/`, `Tests/`, `Package.swift`, the xcframework build script) have been retired and removed (`a397b6812`). `plush` is now pure Rust + `wgpu` (`plushspec`, `plush-animalese`, `plush-loom`). On 2026-12-29 the WGSL writer crate, `wgsl-writer` below, was removed too (#138).

# Rendering techniques

How the plush stage (`PlushMetal`) turns a recipe into a live, furry, talking character, and which
parts another engine can reuse as-is.

## The short version

A recipe is maths, not a model file. The stage runs that maths twice:

1. **Once at load**, on the GPU, to sample the body into a grid, mesh it and bake everything that
   never changes per frame (fur mask, colours, ambient occlusion, bone weights, face anchors).
2. **Every frame**, to skin that mesh, grow fur on it in 14 shells (10 on iPhone) and draw the face on top.

The scene's props behind the character are ray-marched, and they write depth so the mesh sits among them.

```
recipe (JSON) ──► resolved body ──► WGSL ──► Metal            (wgsl-writer, plush-msl)
                                                  │
              load time ──────────────────────────┤
                 sample rest-pose body on a 64×80×64 grid      (sampleRestBodySDF)
                 face anchors from the same grid               (PlushFaceSolver, CPU)
                 Surface Nets mesh                              (SurfaceNets, CPU)
                 per-vertex bake: normal, AO, fur mask,         (bakePlushVertices)
                   albedo, comb direction, head position, 4 bone weights
                                                  │
              every frame ────────────────────────┘
                 1 backdrop ray-march, writes depth            (plushBackdropFragment)
                 2 skinned base mesh                            (plushFurBaseFragment)
                 3 mouth cavity                                 (plushFaceFragment)
                 4 14 instanced fur shells (10 on iPhone)       (plushFurShellFragment)
                 5 eyes, lids and brows                         (plushFaceFragment)
```

## Load time

### Body sampling

`wgsl-writer` writes `plush_coarse`: the body without the fleece (Worley) displacement, so the mesh is
the smooth plush underneath the fur. It also reports which material won, so worn parts such as shoes join the mesh but grow no fur. A compute kernel evaluates it
in the rest pose over a 64×80×64 grid sized from the skeleton's points plus padding.

### Surface Nets

`SurfaceNets.extract` places one vertex per grid cell that the surface crosses, at the average of the
edge crossings, and joins the four cells around every sign-changing grid edge into a quad. The output
is a watertight, smooth mesh with no lookup tables. Same grid, same mesh, on every machine.

### Per-vertex bake

`bakePlushVertices` runs once per vertex:

| Field | How |
|---|---|
| Position | snapped onto the exact surface with 3 gradient steps |
| Normal | central differences of the coarse body |
| Ambient occlusion | 4 taps along the normal, stored in the normal's `w` |
| Fur mask | the recipe's `fur_k` (0 on smooth areas such as a nose); 0 on every non-fur material |
| Material | the winning part's material, in the tangent's `w`; shells skip anything but fur |
| Albedo and sheen | the recipe's own paint rules, through `plush_surface` |
| Comb direction | a downward flow projected onto the surface, so fur lies flat and points down |
| Head position | the vertex in head space, used by ears, mouth and eye holes |
| Bone weights | distance to 13 bone capsules, `exp(-14.5·d)`, best 4 kept, head boosted near the head |

### Face anchors

`PlushFaceSolver` (in `PlushRig`, pure Swift) reads the same grid on the CPU. From the head's centre it
casts along three directions, bisects to the surface and records the point and normal in head space:

- **eye**: the recipe's `eye` mark, mirrored for the left side. The mark's `scale` sizes the bead
  (radius 0.056 × scale);
- **brow**: the recipe's `brow` mark, or the eye direction lifted. Brows are drawn only when the recipe
  has a `brow` mark;
- **mouth**: the recipe's `mouth` mark, or a down-and-forward default. Its normal leans 75% toward the
  head's forward axis so the mouth opens toward the viewer instead of the floor.

Every face part and every fur cut-out reads these anchors, so a new head shape gets a face that sits on
it without engine changes. If a cast misses, the generic defaults stay.

## Every frame

### Backdrop

A full-screen ray-march of the scene's props through `plush_props_distance`, lit by the scene file's
lights, that also writes `[[depth(any)]]`; where no prop is, or a prop's `sky` part wins, the scene's sky
is drawn. The character's mesh is then depth-tested against it, so the character stands on the floor
and behind a block without the backdrop knowing the character exists. The figure's shadow falls only
on the placements the scene marks `shadowed`.

### Skinning

`PlushSkinPalette.deltaMatrices` gives `posed × rest⁻¹` per bone; the vertex shader blends four. Ear
flicks and the tuft are small head-space rotations applied before skinning. A poke dents the surface
along the normal with a Gaussian falloff.

### Shell fur

The base mesh is drawn again 14 times with instancing (10 on iPhone). Shell `i` moves out along the
normal by `i/(n-1) × fur length`, bends a little along the comb direction and sways with a motion vector
built from breathing, walking and hops.

The fur is sherpa: short, round, curled nubs rather than straight hairs. Each shell fragment asks: is
this point inside a nub? One jittered 3D cell grid (frequency 36) holds one nub per cell. A nub is fat
at the root and rounds off at its own random height, and its centre swirls as it rises, so neighbours
overlap into curls. Value-noise clumping varies the height and the shade. Fragments outside every nub
are discarded. Fat nubs read well with few shells, which is what keeps the phone cheap.

When a nub would be smaller than about a pixel, it stops being drawn one by one: the shell blends
toward the nubs' average coverage at that height, measured from the screen derivative of the cell
grid. Distant or small fur turns smooth instead of grainy, and the nub search is skipped there. The
range of light between nub roots and tips is kept narrow for the same reason.

A head tuft sways only when the recipe's body reads the `crest` channel.

Shading per strand: wrap diffuse from the key light, a warm lamp, ambient by height, a fake subsurface
term (light through thin fur), a backlit rim that grows toward the tips, and shell AO darker at the
roots. Blush is a soft Gaussian patch on the cheeks whose strength follows the mood.

Smooth areas (fur mask near 0) keep a very short velvet so muzzles and inner ears read as felt.

### Face

Drawn as small meshes positioned from the anchors:

- **Eyes**: glossy black beads, 40% sunk into the fur, with a soft catchlight and a faint warm depth
  low in the bead. No sclera or iris, like the safety eyes on a real plush.
- **Lids**: fur-coloured caps that rotate shut for blinks, squints and sleepy moods.
- **Brows**: arched pills that tilt and lift with emotion, only for recipes with a `brow` mark.
- **Nose and philtrum**: painted by the recipe (stitch colour), not by the kit.
- **Mouth**: closed, a thin stitched smile in the recipe's stitch colour. Talking opens a small cavity
  with a tongue behind the surface; base and shell fragments inside it are discarded, so it is a real
  hole in the fur. The opening stays small so speech reads as a subtle movement.

The shell fur around each eye fades out so lashes don't grow over the eyeball.

### Face state and voice

`PlushFaceState` holds mouth open, round and smile, brow tilt and lift, squint and blush. Each mood has
a preset. Pet and poke add reactions. Voice adds a viseme on top. The renderer eases toward the target
every frame (`dt × 11`), and visemes faster (`dt × 24`).

Visemes come from the audio itself:

- **Animalese**: each letter maps to one of five vowel mouths; `m`, `b` and `p` close the lips.
- **An app's own speech**: the app measures its output and maps it to the same mouth.

A host passes whichever voice is louder through `PlushStageState.visemeProvider`.

## Performance

Live drawable is capped at 1.5× scale and 1120 px on the long side. Apple M-series, GPU time per frame,
as measured in plush-kit before the move:

| Drawable | Shells | Median | p95 |
|---|---|---|---|
| 1120 × 886 (window) | 14 (Mac) | 3.9 ms | 3.9 ms |
| 517 × 1120 (phone shape) | 14 | 4.2 ms | 4.4 ms |
| 517 × 1120 (phone shape) | 10 (iPhone) | 3.2 ms | 3.4 ms |

With 2 shells the frame takes 1.4 to 2.0 ms (backdrop, mesh and face), so each shell costs about
0.16 ms, mostly blending.

The earlier straight-hair fur (32 shells, two strand grids) took 10.6 ms and 12.8 ms on the same two
sizes.

Load (bake) happens once per character and is cached by the pipeline.

## Two paths

- **Live stage and snapshots** use the mesh and shell fur described above.
- **`plush-compile`** writes the body's four functions (`plush_distance`, `plush_coarse`, `plush_skin`,
  `plush_surface`) as WGSL or Metal (`--target wgsl|metal`), for hosts that draw the character inside
  their own world.

## Porting to another engine

`PlushMetal` is Apple-only. It is never shared directly: another engine reads the same recipe and
re-implements the steps. What carries over:

| Step | Shared as | Port effort |
|---|---|---|
| Recipe, body language, rig, poses, walk | `plushspec`, the Rust core; Swift reads it through the bindings | none |
| Body sampling | `Plush::sample` on a grid, or the WGSL from `wgsl-writer` | small |
| Surface Nets | ~100 lines of plain loops | small |
| Face anchors | ~120 lines of plain maths | small |
| Per-vertex bake | the table above | medium |
| Skinning, shells, face | shader code; Metal to WGSL is close to line-for-line | medium |
| Backdrop with depth | `@builtin(frag_depth)` in WGSL | small |

A crowd engine can stop after the bake: skinned mesh plus a few shells is cheap per instance, while the
full 32-shell fur and face suit a close-up hero.

## Known gaps

- Ear pivots, the blush centre and the fur comb flow are still fixed head-space numbers tuned on the
  first head they were drawn on. They should become recipe marks like the face anchors.
- Phone numbers above are measured on a Mac GPU; a real iPhone has not been timed yet.
- Worn parts are shaded with the fur lighting (no gloss), and an outfit's paint still uses fixed numbers
  in its own space (the sole and toe cap).
