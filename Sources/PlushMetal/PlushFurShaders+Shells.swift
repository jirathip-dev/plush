import Foundation

extension PlushFurShaders {
  internal static let shells = #"""
    static inline float3x3 basisLookAt(float3 fwd) {
        float3 z = normalize(fwd);
        float3 x = normalize(cross(float3(0.0, 1.0, 0.0), z));
        float3 y = cross(z, x);
        return float3x3(x, y, z);
    }

    static inline float3 mirrorX(float3 v, float side) {
        return float3(v.x * side, v.y, v.z);
    }

    static inline float2 mouthPlane(float3 h, constant PlushStageFurUniforms &F, thread float &depth) {
        float3 mn = normalize(F.mouthNormal.xyz);
        float3x3 M = basisLookAt(mn);
        float3 rel = h - F.mouthAnchor.xyz;
        depth = dot(rel, mn);
        return float2(dot(rel, M[0]), dot(rel, M[1]));
    }

    static inline bool nearMouth(float2 mp, float depth) {
        return abs(depth) < 0.08 && length(mp) < 0.17;
    }

    static inline float eyeHoleDistance(float3 h, constant PlushStageFurUniforms &F, thread float &eyeR) {
        eyeR = F.eyeAnchor.w * max(F.headParams.y, 0.5) * max(F.headParams.x, 0.2);
        float3 n = normalize(F.eyeNormal.xyz);
        float3 cR = F.eyeAnchor.xyz - n * eyeR * 0.5;
        float3 cL = mirrorX(cR, -1.0);
        return min(length(h - cL), length(h - cR));
    }

    static inline float2 mouthSize(float4 face0) {
        return float2(mix(0.048, 0.032, face0.y) * (0.8 + 0.2 * face0.x), 0.007 + 0.024 * face0.x);
    }

    static inline float mouthApertureSDF(float2 mp, float4 face0) {
        mp.y += 0.008 * face0.x;
        mp.y -= face0.z * 2.2 * mp.x * mp.x;
        return length(mp / mouthSize(face0)) - 1.0;
    }

    vertex FurVertOut plushFurVertex(
        device const PlushFurVertexIn *verts [[buffer(0)]],
        constant PlushUniforms &u [[buffer(1)]],
        constant PlushStageFurUniforms &F [[buffer(2)]],
        constant float4x4 *bones [[buffer(3)]],
        uint vid [[vertex_id]],
        uint iid [[instance_id]]
    ) {
        PlushFurVertexIn v = verts[vid];
        float3 lp = v.restPos.xyz;
        float3 ln = v.restNormal.xyz;
        float3 lt = v.restTangent.xyz;
        float3 h = v.headPos.xyz;

        if (v.headPos.w > 0.5 && h.y > 0.24) {
            float side = (h.x < 0.0) ? -1.0 : 1.0;
            float earW = smoothstep(0.24, 0.42, h.y) * smoothstep(0.09, 0.18, abs(h.x));
            if (earW > 0.001) {
                float tw = ((side < 0.0) ? F.headParams.w : F.earParams.x) * earW;
                float3 pivot = float3(0.19 * side, 0.34, -0.06);
                float3 rel = h - pivot;
                rel.yz = rot2(rel.yz, tw);
                rel.xy = rot2(rel.xy, tw * 0.35 * side);
                lp += (pivot + rel) - h;
            }
            float tuftW = smoothstep(0.40, 0.50, h.y) * smoothstep(0.14, 0.05, abs(h.x)) * F.earParams.w;
            if (tuftW > 0.001) {
                lp.x += sin(F.earParams.y) * 0.032 * tuftW;
            }
        }

        float4x4 skin =
            bones[v.boneIndices.x] * v.boneWeights.x +
            bones[v.boneIndices.y] * v.boneWeights.y +
            bones[v.boneIndices.z] * v.boneWeights.z +
            bones[v.boneIndices.w] * v.boneWeights.w;

        float3 posedP = (skin * float4(lp, 1.0)).xyz;
        float3 posedN = normalize((skin * float4(ln, 0.0)).xyz);
        float3 posedT = normalize((skin * float4(lt, 0.0)).xyz);

        if (F.earParams.z > 0.01) {
            float3 dp = posedP - F.pokeLocal.xyz;
            float dent = F.earParams.z * 0.075 * exp(-dot(dp, dp) * 26.0);
            posedP -= posedN * dent;
        }

        float3 worldP = (F.worldMatrix * float4(posedP, 1.0)).xyz;
        float3 worldN = normalize((F.worldMatrix * float4(posedN, 0.0)).xyz);
        float3 worldT = normalize((F.worldMatrix * float4(posedT, 0.0)).xyz);

        float shellCount = max(F.motion.w, 2.0);
        float layer = float(iid) / (shellCount - 1.0);
        float furMask = v.restPos.w;
        float furLen = mix(0.008, F.face1.w * 1.18, furMask);
        float3 disp = worldN * (layer * furLen)
            + worldT * (layer * layer * furLen * 0.25)
            + F.motion.xyz * (layer * layer * 0.014 * furMask);
        worldP += disp;

        FurVertOut out;
        out.position = projectWorld(worldP, u);
        out.worldPos = worldP;
        out.worldNormal = worldN;
        out.restPos = v.restPos.xyz;
        out.headPos = h;
        out.albedo = v.albedo.rgb;
        out.furMask = furMask;
        out.layer = layer;
        out.aoHint = v.restNormal.w;
        out.part = v.restTangent.w;
        return out;
    }

    static inline float3 shadePlushFur(
        FurVertOut in,
        constant PlushUniforms &u,
        constant PlushStageFurUniforms &F,
        float3 baseAlb,
        float shellH,
        float strandTint
    ) {
        float3 ro, ta, uu, vv, ww;
        plushCamera(u, ro, ta, uu, vv, ww);
        float3 n = normalize(in.worldNormal);
        float3 v = normalize(ro - in.worldPos);

        float3 keyDir, keyCol, ambCol, lampPos, lampCol;
        float lampPower;
        sceneLighting(u, keyDir, keyCol, ambCol, lampPos, lampPower, lampCol);

        float3 h = in.headPos;
        float hs = (h.x < 0.0) ? -1.0 : 1.0;
        float3 blushC = normalize(float3(0.50 * hs, -0.14, 0.72)) * float3(0.50, 0.46, 0.46);
        float blushDist = length(h - blushC);
        float blushR = mix(0.115, 0.165, F.face0.w);
        float blushMask = exp(-(blushDist * blushDist) / (blushR * blushR)) * smoothstep(0.18, 0.34, h.z);
        float3 blushCol = pow(u.blushColor.rgb, 2.2);
        float3 alb = mix(baseAlb, mix(baseAlb, blushCol, 0.80), blushMask * F.face0.w * 0.62) * strandTint;

        float shellAO = mix(0.74, 1.0, pow(shellH, 0.6)) * in.aoHint;
        float wrap = mix(0.42, 0.58, in.furMask);
        float diffKey = clamp((dot(n, keyDir) + wrap) / (1.0 + wrap), 0.0, 1.0);
        float3 toLamp = lampPos - in.worldPos;
        float lampDist = length(toLamp);
        float diffLamp = clamp((dot(n, toLamp / max(lampDist, 1e-4)) + 0.48) / 1.48, 0.0, 1.0)
            * (lampPower / (1.0 + 0.45 * lampDist * lampDist));

        float rim = pow(1.0 - max(dot(n, v), 0.0), 2.5);
        float3 warmRim = mix(float3(1.0, 0.90, 0.74), float3(0.95, 0.76, 0.62), clamp(u.timeOfDay * 0.5, 0.0, 1.0));
        float backlit = 0.50 + 0.50 * pow(clamp(dot(v, -keyDir) * 0.5 + 0.5, 0.0, 1.0), 1.5);
        float sss = pow(clamp(dot(-n, keyDir) * 0.5 + 0.5, 0.0, 1.0), 2.2) * 0.20 * in.furMask;

        float3 lit = alb * (keyCol * diffKey + lampCol * diffLamp + ambCol * (0.72 + 0.28 * n.y)) * shellAO;
        lit += alb * float3(1.0, 0.68, 0.44) * sss * in.aoHint;
        lit += mix(alb * 1.40, warmRim, 0.55) * rim * backlit * mix(0.22, 0.55, shellH) * mix(0.25, 1.0, in.furMask);
        return lit;
    }

    static inline float closedSmileMask(float2 sp, float smile) {
        sp.y -= smile * 16.0 * sp.x * sp.x;
        float halfW = mix(0.026, 0.04, clamp(smile * 0.5 + 0.5, 0.0, 1.0));
        float dSmile = plush_segment(sp, float2(-halfW, 0.0), float2(halfW, 0.0));
        return 1.0 - smoothstep(0.0028, 0.0056, dSmile);
    }

    fragment half4 plushFurBaseFragment(
        FurVertOut in [[stage_in]],
        constant PlushUniforms &u [[buffer(0)]],
        constant PlushStageFurUniforms &F [[buffer(1)]],
        constant PlushRig &restRig [[buffer(2)]]
    ) {
        float3 h = in.headPos;
        PlushSurface rs = plush_surface(in.restPos, int(round(in.part)), restRig);
        float3 alb = rs.alb;
        float mouthOpen = F.face0.x;
        float mDepth = 0.0;
        float2 mp = mouthPlane(h, F, mDepth);
        if (nearMouth(mp, mDepth)) {
            if (mouthOpen >= 0.045) {
                float ap = mouthApertureSDF(mp, F.face0);
                if (ap < 0.0) discard_fragment();
                float lipRim = smoothstep(0.28, 0.0, ap);
                alb = mix(alb, alb * float3(0.80, 0.72, 0.68), lipRim * 0.55);
            } else {
                float lineMask = closedSmileMask(mp, F.face0.z);
                alb = mix(alb, pow(u.stitchColor.rgb, 2.2), lineMask * 0.94);
            }
        }
        float3 lit = shadePlushFur(in, u, F, alb, 0.06, 0.92);
        return half4(half3(pow(acesFilm(lit), float3(1.0 / 2.2))), 1.0h);
    }

    static inline void conicalFurSample(float3 p, float layer, float mask, thread float &alpha, thread float &tint) {
        float3 cell = floor(p);
        float3 f = fract(p);
        float bestA = 0.0;
        float bestTint = 1.0;
        for (int z = 0; z <= 1; z++) {
            for (int y = 0; y <= 1; y++) {
                for (int x = 0; x <= 1; x++) {
                    float3 g = float3(float(x), float(y), float(z)) - 0.5;
                    float3 c = cell + g;
                    float3 r = plush_hash3_(c);
                    float swirl = r.y * 6.2832 + layer * 5.5;
                    float3 center = g + 0.25 + r * 0.5 + float3(cos(swirl), 0.5 * sin(swirl * 0.7), sin(swirl)) * (0.1 * layer);
                    float hMax = mix(0.3, 1.0, r.z) * mask;
                    if (layer <= hMax) {
                        float t = layer / max(hMax, 1e-4);
                        float rad = 0.62 * sqrt(max(1.0 - 0.75 * t * t, 0.0));
                        float d = length(f - center);
                        float a = smoothstep(rad, rad * 0.1, d);
                        if (a > bestA) {
                            bestA = a;
                            bestTint = mix(0.94, 1.05, r.x);
                        }
                    }
                }
            }
        }
        alpha = bestA;
        tint = bestTint;
    }

    fragment half4 plushFurShellFragment(
        FurVertOut in [[stage_in]],
        constant PlushUniforms &u [[buffer(0)]],
        constant PlushStageFurUniforms &F [[buffer(1)]],
        constant PlushRig &restRig [[buffer(2)]]
    ) {
        float3 cellP = in.restPos * 36.0;
        float lod = smoothstep(0.2, 0.8, length(fwidth(cellP)));
        if (in.layer < 0.01 || in.part > 0.5) discard_fragment();
        float3 h = in.headPos;
        float furMask = in.furMask;
        float mDepth = 0.0;
        float2 mp = mouthPlane(h, F, mDepth);
        if (nearMouth(mp, mDepth)) {
            if (F.face0.x >= 0.045) {
                float ap = mouthApertureSDF(mp, F.face0);
                if (ap < 0.05) discard_fragment();
                furMask *= smoothstep(0.05, 0.35, ap);
            } else {
                float smileM = closedSmileMask(mp, F.face0.z);
                if (smileM > 0.3) discard_fragment();
                furMask *= (1.0 - smileM);
            }
        }
        float eyeR = 0.0;
        float dEye = eyeHoleDistance(h, F, eyeR);
        if (dEye < eyeR * 1.02) discard_fragment();
        furMask *= smoothstep(eyeR * 1.02, eyeR * 1.45, dEye);
        if (furMask < 0.05) discard_fragment();

        float clump = plush_vnoise(in.restPos * 26.0 + float3(3.7, 1.9, 5.3));
        float baseFur = max(furMask, 0.22);
        float effMask = baseFur * mix(0.62, 1.1, clump);
        if (in.layer > effMask) discard_fragment();
        float alpha = 0.0, tint = 1.0;
        if (lod < 0.98) conicalFurSample(cellP, in.layer, effMask, alpha, tint);
        float t = clamp(in.layer / max(effMask, 1e-3), 0.0, 1.0);
        float reach = clamp((effMask - in.layer) / (0.7 * effMask), 0.0, 1.0);
        float coverage = reach * min(1.0, 1.2 * (1.0 - 0.75 * t * t));
        alpha = mix(alpha, coverage, lod) * mix(0.96, 0.62, in.layer);
        tint = mix(tint, 1.0, lod);
        if (alpha < 0.04) discard_fragment();

        PlushSurface rs = plush_surface(in.restPos, 0, restRig);
        tint *= mix(0.9, 1.06, clump);
        float3 lit = shadePlushFur(in, u, F, rs.alb, in.layer, tint);
        return half4(half3(pow(acesFilm(lit), float3(1.0 / 2.2))), half(alpha));
    }
    """#
}
