import Foundation

internal enum PlushFurShaders {
  internal static let baker = #"""
    struct PlushFurVertexIn {
        float4 restPos;
        float4 restNormal;
        float4 restTangent;
        float4 albedo;
        float4 headPos;
        uint4 boneIndices;
        float4 boneWeights;
    };

    struct BakerGridUniforms {
        float4 origin;
        float4 step;
        uint4 dims;
        float4x4 restHeadInv;
        float4 boneCapsStart[13];
        float4 boneCapsEnd[13];
    };

    struct PlushStageFurUniforms {
        float4x4 worldMatrix;
        float4x4 headWorldMatrix;
        float4 face0;
        float4 face1;
        float4 motion;
        float4 headParams;
        float4 earParams;
        float4 pokeLocal;
        float4 eyeAnchor;
        float4 eyeNormal;
        float4 browAnchor;
        float4 browNormal;
        float4 mouthAnchor;
        float4 mouthNormal;
    };

    struct FurVertOut {
        float4 position [[position]];
        float3 worldPos;
        float3 worldNormal;
        float3 restPos;
        float3 headPos;
        float3 albedo;
        float furMask;
        float layer;
        float aoHint;
        float part;
    };

    static inline float sdCapsuleSeg(float3 p, float3 a, float3 b, float r) {
        float3 pa = p - a, ba = b - a;
        float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-5), 0.0, 1.0);
        return length(pa - ba * h) - r;
    }

    static inline float bodyDistance(float3 p, constant PlushRig &R) {
        return plush_coarse(p, R).distance;
    }

    static inline float3 gradBodySDF(float3 p, constant PlushRig &R) {
        const float2 e = float2(1.0, -1.0) * 0.003;
        float3 g =
            e.xyy * bodyDistance(p + e.xyy, R) +
            e.yyx * bodyDistance(p + e.yyx, R) +
            e.yxy * bodyDistance(p + e.yxy, R) +
            e.xxx * bodyDistance(p + e.xxx, R);
        return normalize(g + 1e-6);
    }

    kernel void sampleRestBodySDF(
        device float *field [[buffer(0)]],
        constant BakerGridUniforms &G [[buffer(1)]],
        constant PlushRig &R [[buffer(2)]],
        uint3 gid [[thread_position_in_grid]]
    ) {
        if (gid.x >= G.dims.x || gid.y >= G.dims.y || gid.z >= G.dims.z) return;
        float3 p = G.origin.xyz + float3(gid) * G.step.xyz;
        float d = bodyDistance(p, R);
        uint idx = (gid.z * G.dims.y + gid.y) * G.dims.x + gid.x;
        field[idx] = d;
    }

    kernel void bakePlushVertices(
        device const float4 *rawPos [[buffer(0)]],
        device PlushFurVertexIn *outVerts [[buffer(1)]],
        constant BakerGridUniforms &G [[buffer(2)]],
        constant PlushRig &R [[buffer(3)]],
        constant uint &count [[buffer(4)]],
        uint vid [[thread_position_in_grid]]
    ) {
        if (vid >= count) return;
        float3 p = rawPos[vid].xyz;
        for (int iter = 0; iter < 3; iter++) {
            float d = bodyDistance(p, R);
            float3 g = gradBodySDF(p, R);
            p -= clamp(d, -0.04, 0.04) * g;
        }
        float3 n = gradBodySDF(p, R);
        PlushHit hit = plush_coarse(p, R);
        int part = hit.part;
        float fk = (part == 0) ? hit.fur : 0.0;
        PlushSurface rs = plush_surface(p, max(part, 0), R);

        float occ = 0.0, sca = 1.0;
        for (int i = 0; i < 4; i++) {
            float dist = 0.04 + 0.09 * float(i);
            float dd = bodyDistance(p + n * dist, R);
            occ += (dist - dd) * sca;
            sca *= 0.68;
        }
        float aoBaked = clamp(1.0 - 1.35 * occ, 0.42, 1.0);

        float3 h = (G.restHeadInv * float4(p, 1.0)).xyz;
        float3 flow = mix(float3(0.0, -1.0, -0.10), normalize(float3(h.x * 0.65, -0.85, -0.15)), smoothstep(-0.35, 0.15, h.y));
        float3 tang = flow - n * dot(flow, n);
        float tLen = length(tang);
        tang = (tLen > 1e-4) ? (tang / tLen) : normalize(cross(n, float3(1.0, 0.0, 0.0)));

        float weights[13];
        for (int i = 0; i < 13; i++) {
            float d = sdCapsuleSeg(p, G.boneCapsStart[i].xyz, G.boneCapsEnd[i].xyz, G.boneCapsStart[i].w);
            weights[i] = exp(-max(d, 0.0) * 14.5);
        }
        float headRegion = smoothstep(-0.42, -0.18, h.y) * smoothstep(0.95, 0.55, length(h));
        weights[1] *= (1.0 + 10.0 * headRegion);

        uint topI[4] = { 0, 1, 2, 3 };
        float topW[4] = { 0.0, 0.0, 0.0, 0.0 };
        for (int i = 0; i < 13; i++) {
            float w = weights[i];
            for (int k = 0; k < 4; k++) {
                if (w > topW[k]) {
                    for (int m = 3; m > k; m--) {
                        topW[m] = topW[m - 1];
                        topI[m] = topI[m - 1];
                    }
                    topW[k] = w;
                    topI[k] = uint(i);
                    break;
                }
            }
        }
        float wSum = max(topW[0] + topW[1] + topW[2] + topW[3], 1e-5);
        float4 bw = float4(topW[0], topW[1], topW[2], topW[3]) / wSum;

        PlushFurVertexIn v;
        v.restPos = float4(p, clamp(fk, 0.0, 1.0));
        v.restNormal = float4(n, aoBaked);
        v.restTangent = float4(tang, float(max(part, 0)));
        v.albedo = float4(rs.alb, rs.sheen);
        v.headPos = float4(h, headRegion);
        v.boneIndices = uint4(topI[0], topI[1], topI[2], topI[3]);
        v.boneWeights = bw;
        outVerts[vid] = v;
    }

    """#
}
