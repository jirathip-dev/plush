import Foundation

extension PlushFurShaders {
  internal static let backdrop = #"""
    struct BackdropOut {
        half4 color [[color(0)]];
        float depth [[depth(any)]];
    };

    static inline float3 propsNormal(float3 p, constant PlushProps &props) {
        const float2 e = float2(1.0, -1.0) * 0.004;
        return normalize(
            e.xyy * plush_props_distance(p + e.xyy, props).distance +
            e.yyx * plush_props_distance(p + e.yyx, props).distance +
            e.yxy * plush_props_distance(p + e.yxy, props).distance +
            e.xxx * plush_props_distance(p + e.xxx, props).distance
        );
    }

    static inline float figureShadow(float3 pos, constant PlushUniforms &u) {
        float2 dContact = (pos.xz - u.figure.xy - float2(0.0, 0.06)) / float2(0.46, 0.36);
        float2 dCast = (pos.xz - u.figure.xy - float2(-0.14, -0.18)) / float2(0.56, 0.48);
        float hopFade = 1.0 / (1.0 + u.figure.z * 2.4);
        float cSh = mix(0.42, 1.0, smoothstep(0.22, 1.05, length(dContact)));
        float kSh = mix(0.66, 1.0, smoothstep(0.20, 1.10, length(dCast)));
        return mix(1.0, min(cSh, kSh), hopFade);
    }

    static inline BackdropOut skyOut(float2 at, constant PlushUniforms &u) {
        BackdropOut out;
        float3 sky = skyPortal(at, u);
        out.color = half4(half3(pow(acesFilm(sky), float3(1.0 / 2.2))), 1.0h);
        out.depth = 0.9999;
        return out;
    }

    fragment BackdropOut plushBackdropFragment(
        VertexOut in [[stage_in]],
        constant PlushUniforms &u [[buffer(0)]],
        constant PlushProps &props [[buffer(1)]],
        constant float *shadowed [[buffer(2)]]
    ) {
        float2 res = max(u.resolution, float2(1.0));
        float2 p = (2.0 * float2(in.position.x, res.y - in.position.y) - res) / res.y;
        float3 ro, ta, uu, vv, ww;
        plushCamera(u, ro, ta, uu, vv, ww);
        float3 rd = normalize(p.x * uu + p.y * vv + u.camera.z * ww);

        float t = 0.0;
        PlushHit hit;
        hit.distance = 1e9;
        hit.part = -1;
        for (int i = 0; i < 96; i++) {
            hit = plush_props_distance(ro + rd * t, props);
            if (hit.distance < 0.0016 * max(t, 1.0) || t > 11.5) break;
            t += hit.distance;
        }
        if (hit.part == PLUSH_PART_SKY) return skyOut((ro + rd * t).xy, u);
        if (t > 11.5 || hit.part < 0) return skyOut(float2(rd.x * 2.0, rd.y * 2.5 + 1.5), u);

        float3 pos = ro + rd * t;
        float3 n = propsNormal(pos, props);
        float3 v = -rd;
        PlushSurface s = plush_props_surface(pos, hit.part, props);

        float3 keyDir, keyCol, ambCol, lampPos, lampCol;
        float lampPower;
        sceneLighting(u, keyDir, keyCol, ambCol, lampPos, lampPower, lampCol);

        float sh = (shadowed[hit.part] > 0.5) ? figureShadow(pos, u) : 1.0;
        float diffKey = clamp((dot(n, keyDir) + s.wrap) / (1.0 + s.wrap), 0.0, 1.0) * sh;
        float3 toLamp = lampPos - pos;
        float lampDist = length(toLamp);
        float diffLamp = clamp((dot(n, toLamp / max(lampDist, 1e-4)) + 0.38) / 1.38, 0.0, 1.0)
            * (lampPower / (1.0 + 0.50 * lampDist * lampDist));
        float fresnel = pow(1.0 - max(dot(n, v), 0.0), 2.5);
        float3 rimCol = mix(float3(1.0, 0.94, 0.84), float3(0.88, 0.74, 0.62), clamp(u.timeOfDay * 0.5, 0.0, 1.0));

        float3 lit = s.alb * (keyCol * diffKey + lampCol * diffLamp + ambCol * (0.68 + 0.32 * n.y));
        lit += rimCol * fresnel * (0.06 + s.sheen);
        lit += float3(pow(max(dot(n, normalize(keyDir + v)), 0.0), s.gloss) * s.spec) + s.emit;
        lit *= (1.0 - 0.13 * dot(p * 0.55, p * 0.55));
        BackdropOut out;
        out.color = half4(half3(pow(acesFilm(lit), float3(1.0 / 2.2))), 1.0h);
        out.depth = depthFromWorld(pos, ro, ww);
        return out;
    }

    """#
}
