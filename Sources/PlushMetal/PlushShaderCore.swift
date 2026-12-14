import Foundation

internal enum PlushShaderCore {
  internal static let source = #"""
    using namespace metal;

    struct VertexOut {
        float4 position [[position]];
        float2 uv;
    };

    struct PlushLights {
        float4 keyDir;
        float4 accentPos;
        float4 accentColor;
        float4 accentPower;
        float4 dayKey;
        float4 duskKey;
        float4 nightKey;
        float4 dayAmbient;
        float4 duskAmbient;
        float4 nightAmbient;
    };

    struct PlushSky {
        float4 dayHorizon;
        float4 dayZenith;
        float4 duskHorizon;
        float4 duskZenith;
        float4 nightHorizon;
        float4 nightZenith;
    };

    struct PlushUniforms {
        float2 resolution;
        float time;
        float timeOfDay;
        float2 gaze;
        float4 figure;
        float4 camera;
        float4 camTarget;
        float4 furColor;
        float4 blushColor;
        float4 stitchColor;
        PlushLights lights;
        PlushSky sky;
    };

    vertex VertexOut plushVertex(uint vid [[vertex_id]]) {
        float2 p = float2((vid == 1) ? 3.0 : -1.0, (vid == 2) ? 3.0 : -1.0);
        VertexOut o;
        o.position = float4(p, 0.0, 1.0);
        o.uv = p * 0.5 + 0.5;
        return o;
    }

    static inline float2 rot2(float2 v, float a) {
        float c = cos(a), s = sin(a);
        return float2(c * v.x - s * v.y, s * v.x + c * v.y);
    }

    static inline float3 acesFilm(float3 x) {
        return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0);
    }

    static inline float3 skyPortal(float2 pxy, constant PlushUniforms &u) {
        constant PlushSky &S = u.sky;
        float tod = u.timeOfDay;
        float time = u.time;
        float y = clamp((pxy.y - 0.95) / 1.75, 0.0, 1.0);
        float3 dayCol = mix(S.dayHorizon.xyz, S.dayZenith.xyz, y);
        float cl = smoothstep(0.55, 0.78, plush_vnoise(float3(pxy.x * 2.0 + time * 0.04, pxy.y * 2.5, 1.2)));
        dayCol = mix(dayCol, float3(1.0, 0.99, 0.96), cl * 0.65);

        float3 duskCol = mix(S.duskHorizon.xyz, S.duskZenith.xyz, pow(y, 0.75));
        duskCol += float3(1.0, 0.76, 0.42) * exp(-length(pxy - float2(0.42, 1.40)) * 2.4) * 0.85;

        float3 nightCol = mix(S.nightHorizon.xyz, S.nightZenith.xyz, y);
        float2 moonP = float2(0.52, 2.15);
        float crescent = max(smoothstep(0.16, 0.135, length(pxy - moonP)) - smoothstep(0.15, 0.125, length(pxy - (moonP + float2(0.055, 0.04)))) * 0.85, 0.0);
        nightCol += float3(0.98, 0.93, 0.78) * crescent * 1.35;
        float2 sg = floor(pxy * 24.0);
        float st = plush_hash1_(float3(sg, 3.7));
        if (st > 0.962) {
            float tw = 0.55 + 0.45 * sin(time * 2.6 + st * 40.0);
            nightCol += float3(0.95, 0.96, 1.0) * smoothstep(0.24, 0.04, length(fract(pxy * 24.0) - 0.5)) * tw;
        }
        if (tod < 1.0) return mix(dayCol, duskCol, tod);
        return mix(duskCol, nightCol, clamp(tod - 1.0, 0.0, 1.0));
    }

    static inline float3 byTimeOfDay(float tod, float3 day, float3 dusk, float3 night) {
        return (tod < 1.0) ? mix(day, dusk, tod) : mix(dusk, night, clamp(tod - 1.0, 0.0, 1.0));
    }

    static inline void sceneLighting(
        constant PlushUniforms &u,
        thread float3 &keyDir, thread float3 &keyCol,
        thread float3 &ambCol, thread float3 &lampPos,
        thread float &lampPower, thread float3 &lampCol
    ) {
        constant PlushLights &L = u.lights;
        float tod = u.timeOfDay;
        keyDir = normalize(L.keyDir.xyz);
        keyCol = byTimeOfDay(tod, L.dayKey.xyz, L.duskKey.xyz, L.nightKey.xyz);
        ambCol = byTimeOfDay(tod, L.dayAmbient.xyz, L.duskAmbient.xyz, L.nightAmbient.xyz);
        lampPos = L.accentPos.xyz;
        lampCol = L.accentColor.xyz;
        float3 power = L.accentPower.xyz;
        lampPower = byTimeOfDay(tod, float3(power.x), float3(power.y), float3(power.z)).x;
    }

    static inline void plushCamera(
        constant PlushUniforms &u,
        thread float3 &ro, thread float3 &ta,
        thread float3 &uu, thread float3 &vv, thread float3 &ww
    ) {
        ta = float3(u.figure.x * 0.25 + u.camTarget.x, u.camTarget.y, u.figure.y * 0.20 + u.camTarget.z);
        float2 camXZ = rot2(float2(0.0, u.camera.x), clamp(u.camera.y, -0.95, 0.95));
        ro = float3(camXZ.x + ta.x * 0.4, u.camTarget.w, camXZ.y);
        ww = normalize(ta - ro);
        uu = normalize(cross(ww, float3(0.0, 1.0, 0.0)));
        vv = cross(uu, ww);
    }

    static inline float4 projectWorld(float3 worldP, constant PlushUniforms &u) {
        float3 ro, ta, uu, vv, ww;
        plushCamera(u, ro, ta, uu, vv, ww);
        float3 rel = worldP - ro;
        float cx = dot(rel, uu);
        float cy = dot(rel, vv);
        float cz = dot(rel, ww);
        float aspect = max(u.resolution.x, 1.0) / max(u.resolution.y, 1.0);
        const float nearZ = 0.1;
        const float farZ = 20.0;
        return float4(
            (u.camera.z / aspect) * cx,
            u.camera.z * cy,
            (farZ / (farZ - nearZ)) * (cz - nearZ),
            cz
        );
    }

    static inline float depthFromWorld(float3 worldP, float3 ro, float3 ww) {
        float cz = dot(worldP - ro, ww);
        const float nearZ = 0.1;
        const float farZ = 20.0;
        return clamp((farZ / (farZ - nearZ)) * (cz - nearZ) / max(cz, 1e-4), 0.0, 0.9999);
    }

    """#
}
