import simd

extension Vec2 {
  /// The same two floats as a SIMD vector.
  public var simd: SIMD2<Float> { SIMD2(x, y) }

  /// The record of a SIMD vector.
  public init(_ v: SIMD2<Float>) { self.init(x: v.x, y: v.y) }
}

extension Vec3 {
  /// The same point as a SIMD vector.
  public var simd: SIMD3<Float> { SIMD3(x, y, z) }

  /// The record of a SIMD vector.
  public init(_ v: SIMD3<Float>) { self.init(x: v.x, y: v.y, z: v.z) }
}

extension Vec4 {
  /// The same four floats as a SIMD vector.
  public var simd: SIMD4<Float> { SIMD4(x, y, z, w) }
}

extension Rotation {
  /// The same rotation as a column-major SIMD matrix.
  public var simd: simd_float3x3 { simd_float3x3(rows: [row0.simd, row1.simd, row2.simd]) }
}

extension Frame {
  /// The frame as one affine matrix: a point goes to `origin + s * rotation * p`.
  public var matrix: simd_float4x4 {
    let rs = s * rotation.simd
    return simd_float4x4(
      SIMD4(rs.columns.0, 0), SIMD4(rs.columns.1, 0), SIMD4(rs.columns.2, 0),
      SIMD4(origin.simd, 1))
  }

  /// The matrix that takes a world point back into the frame.
  public var inverse: simd_float4x4 { matrix.inverse }
}
