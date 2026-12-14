import Foundation
import PlushCore
import PlushRig
import simd

extension PlushMetalRenderer {
  public static func shortestAngleDelta(from a: Float, to b: Float) -> Float {
    var diff = (b - a).truncatingRemainder(dividingBy: 2 * .pi)
    if diff > .pi { diff -= 2 * .pi }
    if diff < -.pi { diff += 2 * .pi }
    return diff
  }

  public func stepRig(dt: Float, elapsed: Float) {
    stepImpulses(dt: dt, elapsed: elapsed)
    stepBlinkAndGaze(dt: dt)
    stepTalk(dt: dt, elapsed: elapsed)
    stepPose(dt: dt)
    stepWander(dt: dt)
  }

  private func stepImpulses(dt: Float, elapsed: Float) {
    smoothTod += (state.timeOfDay - smoothTod) * min(1.0, dt * 4.0)
    camOrbit += (state.camOrbitTarget - camOrbit) * min(1.0, dt * 7.0)

    if state.pokePulse > 0.5 {
      state.pokePulse = 0
      pokeTimer = 0
    }
    pokeTimer += dt
    pokeSpring = pokeTimer < 0.75 ? exp(-pokeTimer * 5.5) * cos(pokeTimer * 18.0) : 0
    poke = max(0, pokeSpring)

    if state.armWaveImpulse > 0.5 {
      state.armWaveImpulse = 0
      waveTimer = 0
    }
    waveTimer += dt
    armWave = waveTimer < 1.1 ? sin(min(waveTimer / 1.1, 1.0) * .pi) : 0

    if state.petPulse > 0 {
      pet = max(pet, state.petPulse)
      state.petPulse = 0
    }
    let targetPet: Float = state.isPetting ? 1.0 : 0.0
    pet += (targetPet - pet) * min(1.0, dt * 6.5)

    earLTimer -= dt
    earRTimer -= dt
    if earLTimer < -0.35 { earLTimer = Float.random(in: 2.5...6.0) }
    if earRTimer < -0.35 { earRTimer = Float.random(in: 2.5...6.0) }
    let twL: Float = earLTimer < 0 ? sin(-earLTimer / 0.35 * .pi) * 0.22 : 0
    let twR: Float = earRTimer < 0 ? sin(-earRTimer / 0.35 * .pi) * 0.22 : 0
    earL = twL + state.listenPerk + pet * -0.14 + poke * 0.22
    earR = twR + state.listenPerk + pet * -0.14 + poke * 0.22
    tuft = sin(elapsed * 3.1) * 0.06 + talk * 0.14 * sin(elapsed * 18.0)
  }

  private func stepBlinkAndGaze(dt: Float) {
    nextBlink -= dt
    if nextBlink <= 0 {
      blinkPhase = 1.0
      nextBlink = Float.random(in: 2.2...4.8)
    }
    var blinkVal: Float = 0
    if blinkPhase > 0 {
      blinkPhase = max(0, blinkPhase - dt * 6.0)
      blinkVal = sin(blinkPhase * .pi)
    }
    blink = max(blinkVal, poke * 0.7)

    nextGlance -= dt
    if nextGlance <= 0 {
      idleGlance =
        Float.random(in: 0...1) < 0.45
        ? .zero
        : SIMD2<Float>(Float.random(in: -0.65...0.65), Float.random(in: -0.25...0.35))
      nextGlance = Float.random(in: 2.8...5.5)
    }
    let targetGaze =
      state.isPetting ? state.gazeTarget : (state.gazeTarget * 0.5 + idleGlance * 0.5)
    gaze += (targetGaze - gaze) * min(1.0, dt * 5.0)
  }

  private func stepTalk(dt: Float, elapsed: Float) {
    let target: Viseme
    if let vp = state.visemeProvider {
      target = vp()
    } else {
      let rawEnv =
        state.talkEnvelopeProvider?()
        ?? (state.isTalking ? (0.35 + 0.35 * abs(sin(elapsed * 14.0))) : 0)
      let open = min(rawEnv * 1.25, 1.0)
      let round = open > 0.04 ? (0.45 + 0.38 * sin(elapsed * 9.5)) : 0
      target = Viseme(open: open, round: round, smile: 0.25)
    }
    let k = min(1.0, dt * 24.0)
    smoothViseme.open += (target.open - smoothViseme.open) * k
    smoothViseme.round += (target.round - smoothViseme.round) * k
    smoothViseme.smile += (target.smile - smoothViseme.smile) * k
    talk = smoothViseme.open

    let moodFace = PlushFaceState.forMood(state.mood, pet: pet, poke: poke)
      .applyingViseme(smoothViseme)
    currentFace = currentFace.blended(toward: moodFace, min(1.0, dt * 11.0))
  }

  private func pickWalkSpot(dt: Float) {
    let busy = state.isPetting || state.isTalking || state.isBusy || poke > 0.1
    let waypoints = state.scene.waypoints
    guard state.isWandering, !busy, state.walkTargetXZ == nil, waypoints.count >= 2 else { return }
    nextWanderIn -= dt
    guard nextWanderIn <= 0 else { return }
    var next = Int.random(in: 0..<waypoints.count)
    if next == waypointIndex { next = (next + 1) % waypoints.count }
    waypointIndex = next
    state.walkTargetXZ = waypoints[next].posXz.simd
    state.desiredIdleYaw = waypoints[next].yaw
    nextWanderIn = Float.random(in: 5.5...9.0)
  }

  private func stepWander(dt: Float) {
    pickWalkSpot(dt: dt)
    if walker?.plush !== state.plush {
      walker = (state.plush, Walker(plush: state.plush, at: Vec2(state.plushPosXZ), heading: 0))
    }
    guard let walker = walker?.walker else { return }
    let towards = state.walkTargetXZ ?? (state.isWandering ? nil : .zero)
    let now = walker.step(
      dt: dt, towards: towards.map(Vec2.init), pose: currentPose, feet: .placed,
      ground: state.ground)
    if now.arrived { state.walkTargetXZ = nil }
    stance = now
    walkSpeed = now.speed
    let origin = now.place.world.origin
    state.plushPosXZ = SIMD2(origin.x, origin.z)

    let r = now.place.world.rotation.row0
    let heading = atan2(r.z, r.x)
    let idleYaw =
      state.isBusy && state.walkTargetXZ == nil
      ? state.camOrbitTarget : (state.isWandering ? state.desiredIdleYaw : 0)
    let turn = walkSpeed > 0.05 ? 0 : Self.shortestAngleDelta(from: heading, to: idleYaw)
    facingTurn += (turn - facingTurn) * min(1.0, dt * 5.2)
    facingYaw = heading + facingTurn
  }

  private func stepPose(dt: Float) {
    let baseName = walkSpeed > 0.15 ? "steady" : (state.moodPoses[state.mood] ?? "steady")
    var target = state.poses[baseName] ?? standPose()
    target.view = 0
    if !poseInitialized {
      currentPose = target
      poseInitialized = true
    } else {
      currentPose = blend(a: currentPose, b: target, t: min(1.0, dt * 7.5))
      currentPose.eyes = target.eyes
    }
  }

  public func makeRigState(elapsed: Float, squash: Float) -> PlushRigState {
    var rigState = PlushRigState(pose: stance?.pose ?? currentPose)
    rigState.petPose = state.poses[state.petPose].map { p in
      var q = p
      q.view = 0
      return q
    }
    rigState.pokePose = state.poses[state.pokePose].map { p in
      var q = p
      q.view = 0
      return q
    }

    rigState.pose.roll += sin(elapsed * 1.15) * 2.4
    rigState.pose.tail += sin(elapsed * 3.6) * 3.5
    if armWave > 0.01 {
      let wave = armWave
      rigState.pose.armR.x += (-150 - rigState.pose.armR.x) * wave
      rigState.pose.armR.y += (46 - rigState.pose.armR.y) * wave
      rigState.pose.elbowR += (34 + 20 * sin(elapsed * 9) - rigState.pose.elbowR) * wave
    }
    rigState.pose.head.x += talk * 5.0 * sin(elapsed * 18.0) - poke * 7.0
    let origin = stance?.place.world.origin.simd ?? .zero
    rigState.position = origin + SIMD3(0, hop, 0)
    rigState.yaw = facingYaw
    rigState.squash = squash
    rigState.blink = blink
    rigState.earL = earL + (stance?.ears ?? 0)
    rigState.earR = earR + (stance?.ears ?? 0)
    rigState.crest = tuft
    rigState.gaze = gaze
    rigState.headYaw = max(-0.35, min(0.35, gaze.x * 0.35))
    rigState.headPitch = max(-0.22, min(0.22, -gaze.y * 0.20))
    rigState.poke = poke
    rigState.pet = pet
    return rigState
  }
}
