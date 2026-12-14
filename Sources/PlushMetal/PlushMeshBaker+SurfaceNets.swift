import Foundation
import simd

internal struct SurfaceNetMesh {
  internal var positions: [SIMD4<Float>]
  internal var indices: [UInt32]
}

internal enum SurfaceNets {
  private static let edges: [(Int, Int)] = [
    (0, 1), (2, 3), (4, 5), (6, 7),
    (0, 2), (1, 3), (4, 6), (5, 7),
    (0, 4), (1, 5), (2, 6), (3, 7),
  ]
  private static let corners: [SIMD3<Float>] = [
    SIMD3(0, 0, 0), SIMD3(1, 0, 0), SIMD3(0, 1, 0), SIMD3(1, 1, 0),
    SIMD3(0, 0, 1), SIMD3(1, 0, 1), SIMD3(0, 1, 1), SIMD3(1, 1, 1),
  ]
  private static let axes = [SIMD3<Int>(1, 0, 0), SIMD3<Int>(0, 1, 0), SIMD3<Int>(0, 0, 1)]

  internal static func extract(
    field: UnsafePointer<Float>,
    dims: SIMD3<Int>,
    origin: SIMD3<Float>,
    step: SIMD3<Float>
  ) -> SurfaceNetMesh {
    let cells = dims &- 1
    var cellToVert = [Int32](repeating: -1, count: cells.x * cells.y * cells.z)
    var positions: [SIMD4<Float>] = []
    positions.reserveCapacity(16_384)

    for z in 0..<cells.z {
      for y in 0..<cells.y {
        for x in 0..<cells.x {
          let vals = corners.map { c in
            field[index(SIMD3(x + Int(c.x), y + Int(c.y), z + Int(c.z)), dims)]
          }
          guard let local = cellVertex(vals) else { continue }
          let world = origin + (local + SIMD3<Float>(Float(x), Float(y), Float(z))) * step
          cellToVert[index(SIMD3(x, y, z), cells)] = Int32(positions.count)
          positions.append(SIMD4<Float>(world, 0))
        }
      }
    }

    var indices: [UInt32] = []
    indices.reserveCapacity(positions.count * 6)
    for axis in 0..<3 {
      emitQuads(axis: axis, field: field, cellToVert: cellToVert, dims: dims, into: &indices)
    }
    return SurfaceNetMesh(positions: positions, indices: indices)
  }

  private static func index(_ p: SIMD3<Int>, _ size: SIMD3<Int>) -> Int {
    (p.z * size.y + p.y) * size.x + p.x
  }

  private static func cellVertex(_ vals: [Float]) -> SIMD3<Float>? {
    var mask = 0
    for i in 0..<8 where vals[i] < 0 { mask |= (1 << i) }
    if mask == 0 || mask == 255 { return nil }
    var sum = SIMD3<Float>.zero
    var count: Float = 0
    for (a, b) in edges where ((mask >> a) & 1) != ((mask >> b) & 1) {
      let t = max(0, min(1, vals[a] / (vals[a] - vals[b])))
      sum += corners[a] + (corners[b] - corners[a]) * t
      count += 1
    }
    return sum / max(count, 1)
  }

  private static func emitQuads(
    axis: Int,
    field: UnsafePointer<Float>,
    cellToVert: [Int32],
    dims: SIMD3<Int>,
    into indices: inout [UInt32]
  ) {
    let cells = dims &- 1
    let ea = axes[axis]
    let eb = axes[(axis + 1) % 3]
    let ec = axes[(axis + 2) % 3]
    let lo = SIMD3<Int>(repeating: 1) &- ea
    let hi = dims &- 1
    for z in lo.z..<hi.z {
      for y in lo.y..<hi.y {
        for x in lo.x..<hi.x {
          let p = SIMD3(x, y, z)
          let d0 = field[index(p, dims)]
          let d1 = field[index(p &+ ea, dims)]
          guard (d0 < 0) != (d1 < 0) else { continue }
          let quad = [p &- eb &- ec, p &- ec, p, p &- eb].map { cellToVert[index($0, cells)] }
          appendQuad(quad, flip: d0 >= 0, into: &indices)
        }
      }
    }
  }

  private static func appendQuad(_ q: [Int32], flip: Bool, into indices: inout [UInt32]) {
    guard q.allSatisfy({ $0 >= 0 }) else { return }
    let u = q.map { UInt32($0) }
    if flip {
      indices.append(contentsOf: [u[0], u[2], u[1], u[0], u[3], u[2]])
    } else {
      indices.append(contentsOf: [u[0], u[1], u[2], u[0], u[2], u[3]])
    }
  }
}
