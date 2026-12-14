import Foundation

extension PlushFurShaders {
  internal static let faceParts = #"""
    struct PlushFaceVertexIn {
        float4 pos;
        float4 normal;
        float4 uv;
    };

    struct FaceVertOut {
        float4 position [[position]];
        float3 worldPos;
        float3 worldNormal;
        float3 localDir;
        float2 uv;
        float part;
        float side;
    };

    vertex FaceVertOut plushFaceVertex(
        device const PlushFaceVertexIn *verts [[buffer(0)]],
        constant PlushUniforms &u [[buffer(1)]],
        constant PlushStageFurUniforms &F [[buffer(2)]],
        uint vid [[vertex_id]]
    ) {
        PlushFaceVertexIn v = verts[vid];
        int part = int(round(v.pos.w));
        float side = v.normal.w;
        float3 lp = v.pos.xyz;
        float3 ln = v.normal.xyz;

        float3 headPos = float3(0.0);
        float3 headNorm = float3(0.0, 0.0, 1.0);
        float3 localDir = lp;
        bool visible = true;

        float headScale = max(F.headParams.x, 0.2);
        float eyeScale = max(F.headParams.y, 0.5);
        float blink = clamp(F.headParams.z, 0.0, 1.0);
        float mouthOpen = F.face0.x;
        float mouthSmile = F.face0.z;
        float browTilt = F.face1.x;
        float browRaise = F.face1.y;
        float eyeSquint = F.face1.z;

        if (part <= 5) {
            float3 eyeN = normalize(mirrorX(F.eyeNormal.xyz, side));
            float eyeR = F.eyeAnchor.w * eyeScale * headScale;
            float3 eyeCenter = mirrorX(F.eyeAnchor.xyz, side) - eyeN * eyeR * 0.4;
            float3 eyeFwd = normalize(mix(eyeN, float3(0.0, 0.0, 1.0), 0.55));
            float3x3 lidFrame = basisLookAt(eyeFwd);

            if (part == 0 || part == 1) {
                float3 lookDir = normalize(eyeFwd + float3(u.gaze.x * 0.26, u.gaze.y * 0.20, 0.0));
                float3x3 gazeM = basisLookAt(lookDir);
                float3 gp = gazeM * lp;
                float3 gn = gazeM * ln;
                localDir = lp;
                headPos = eyeCenter + gp * eyeR;
                headNorm = normalize(gn);
            } else {
                bool isUpper = (part == 2 || part == 3);
                float lidR = eyeR * 1.12;
                float closeAmt = clamp(blink + (isUpper ? max(0.0, -browRaise) * 0.25 : 0.0), 0.0, 1.0);
                float angle;
                if (isUpper) {
                    float openAng = -0.84 - browRaise * 0.18;
                    float closedAng = 0.10;
                    angle = mix(openAng, closedAng, max(closeAmt, eyeSquint * 0.28));
                } else {
                    float openAng = 0.90;
                    float closedAng = 0.42;
                    angle = mix(openAng, closedAng, max(eyeSquint * 0.78, blink * 0.22));
                }
                float3 pLid = lp;
                float3 nLid = ln;
                pLid.yz = rot2(pLid.yz, angle);
                nLid.yz = rot2(nLid.yz, angle);
                float tiltAng = isUpper ? (-side * browTilt * 0.28) : (side * eyeSquint * 0.08);
                pLid.xy = rot2(pLid.xy, tiltAng);
                nLid.xy = rot2(nLid.xy, tiltAng);
                headPos = eyeCenter + lidFrame * (pLid * lidR);
                headNorm = normalize(lidFrame * nLid);
            }
        } else if (part == 6 || part == 7) {
            visible = F.browAnchor.w > 0.5;
            float3 browN = normalize(mirrorX(F.browNormal.xyz, side));
            float3x3 browFrame = basisLookAt(browN);
            float3 browAt = mirrorX(F.browAnchor.xyz, side) + browN * 0.006
                + browFrame[1] * (browRaise * 0.028 * headScale);
            float3 pB = lp * float3(0.92, 0.92, 0.85);
            float3 nB = ln;
            float tilt = -side * browTilt * 0.34;
            pB.xy = rot2(pB.xy, tilt);
            nB.xy = rot2(nB.xy, tilt);
            headPos = browAt + browFrame * (pB * headScale);
            headNorm = normalize(browFrame * nB);
        } else {
            if (mouthOpen < 0.045) {
                visible = false;
            } else {
                float2 ms = mouthSize(F.face0) * 1.15;
                float mw = ms.x;
                float mh = ms.y;
                float3 mouthN = normalize(F.mouthNormal.xyz);
                float3x3 mouthFrame = basisLookAt(mouthN);
                float3 mc = F.mouthAnchor.xyz - mouthFrame[1] * (0.008 * mouthOpen * headScale);
                float3 pM = lp * float3(mw, mh, 0.06);
                pM.y += mouthSmile * 2.2 * pM.x * pM.x;
                headPos = mc + mouthFrame * (pM * headScale);
                headNorm = normalize(mouthFrame * normalize(ln / float3(mw, mh, 0.06)));
            }
        }

        float3 worldP = visible ? (F.headWorldMatrix * float4(headPos, 1.0)).xyz : float3(0.0, -100.0, 0.0);
        float3 worldN = normalize((F.headWorldMatrix * float4(headNorm, 0.0)).xyz);

        FaceVertOut out;
        out.position = visible ? projectWorld(worldP, u) : float4(2.0, 2.0, 2.0, 1.0);
        out.worldPos = worldP;
        out.worldNormal = worldN;
        out.localDir = localDir;
        out.uv = v.uv.xy;
        out.part = float(part);
        out.side = side;
        return out;
    }

    fragment half4 plushFaceFragment(
        FaceVertOut in [[stage_in]],
        constant PlushUniforms &u [[buffer(0)]],
        constant PlushStageFurUniforms &F [[buffer(1)]]
    ) {
        int part = int(round(in.part));
        float3 ro, ta, uu, vv, ww;
        plushCamera(u, ro, ta, uu, vv, ww);
        float3 n = normalize(in.worldNormal);
        float3 v = normalize(ro - in.worldPos);

        float3 keyDir, keyCol, ambCol, lampPos, lampCol;
        float lampPower;
        sceneLighting(u, keyDir, keyCol, ambCol, lampPos, lampPower, lampCol);

        float3 lit = float3(0.0);
        if (part == 0 || part == 1) {
            float3 ld = normalize(in.localDir);
            float3 bead = pow(float3(0.035, 0.026, 0.024), 2.2);
            float3 deep = pow(float3(0.16, 0.09, 0.06), 2.2);
            float3 alb = mix(bead, deep, smoothstep(0.1, -0.7, ld.y) * smoothstep(0.2, 0.9, ld.z) * 0.6);
            float diff = clamp((dot(n, keyDir) + 0.35) / 1.35, 0.0, 1.0);
            lit = alb * (keyCol * diff + ambCol * 0.9);
            float hl1 = smoothstep(0.22, 0.12, length(ld.xy - float2(-0.3, 0.34))) * step(0.0, ld.z);
            float hl2 = smoothstep(0.09, 0.04, length(ld.xy - float2(0.3, -0.24))) * step(0.0, ld.z);
            float spec = pow(max(dot(n, normalize(keyDir + v)), 0.0), 140.0) * 1.4;
            float fres = pow(1.0 - max(dot(n, v), 0.0), 3.0) * 0.18;
            lit += float3(1.0, 0.98, 0.95) * (hl1 * 1.2 + hl2 * 0.6 + spec + fres);
        } else if (part >= 2 && part <= 5) {
            float3 furAlb = pow(u.furColor.rgb, 2.2);
            float3 alb = furAlb * mix(1.0, 0.7, smoothstep(0.85, 1.0, in.uv.y));
            float diff = clamp((dot(n, keyDir) + 0.55) / 1.55, 0.0, 1.0);
            float rim = pow(1.0 - max(dot(n, v), 0.0), 2.4) * 0.32;
            lit = alb * (keyCol * diff + ambCol * 0.88) + alb * rim;
        } else if (part == 6 || part == 7) {
            float3 furAlb = pow(u.furColor.rgb, 2.2) * 0.66;
            float diff = clamp((dot(n, keyDir) + 0.55) / 1.55, 0.0, 1.0);
            float rim = pow(1.0 - max(dot(n, v), 0.0), 2.2) * 0.32;
            lit = furAlb * (keyCol * diff + ambCol * 0.90) + furAlb * rim;
        } else if (part == 8) {
            float3 cavity = pow(float3(0.18, 0.045, 0.065), 2.2);
            float depthShade = mix(0.45, 1.0, clamp(in.uv.y, 0.0, 1.0));
            lit = cavity * depthShade * (keyCol * 0.45 + ambCol * 0.65);
        } else {
            float3 tongue = pow(float3(0.92, 0.44, 0.50), 2.2);
            float diff = clamp((dot(n, keyDir) + 0.40) / 1.40, 0.0, 1.0);
            float spec = pow(max(dot(n, normalize(keyDir + v)), 0.0), 42.0) * 0.48;
            lit = tongue * (keyCol * diff + ambCol * 0.72) + float3(1.0, 0.86, 0.88) * spec;
        }

        return half4(half3(pow(acesFilm(lit), float3(1.0 / 2.2))), 1.0h);
    }
    """#
}
