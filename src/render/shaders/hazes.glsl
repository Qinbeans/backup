// Dust that hangs where something went off. It is thickest in its middle, and ends softly.
uniform float hazes;       // how many there are, up to 4
uniform vec3 hazeAt[4];    // the middle of each, in metres
uniform vec4 hazeHalf[4];  // how far it gets to each side, and how thick it is
uniform vec3 hazeColor[4]; // as it is lit there

// The colour that something has behind them. What shines by itself gets through better.
vec3 behindHazes(vec3 lit, float shines) {
    vec3 way = place - eye;
    float away = length(way);
    for (int i = 0; i < int(hazes); i++) {
        // Where the way is within it, from 0 at the eye to 1.
        vec3 from = (eye - hazeAt[i]) / hazeHalf[i].xyz;
        vec3 along = way / hazeHalf[i].xyz;
        float a = dot(along, along), b = dot(from, along), c = dot(from, from) - 1.0;
        float root = b * b - a * c;
        if (root <= 0.0) continue;
        root = sqrt(root);
        float near = max((-b - root) / a, 0.0), far = min((-b + root) / a, 1.0);
        if (far <= near) continue;
        float much = c * (near - far) + b * (near * near - far * far) + a * (near * near * near - far * far * far) / 3.0;
        // Uneven, as air is.
        vec3 at = eye + way * (near + far) * 0.5;
        float swells = wave(at.x * 0.23 + at.z * 0.09 + at.y * 0.17) * 0.3
            + wave(at.z * 0.21 - at.x * 0.13 + wave(at.y * 0.4 + at.x * 0.1) * 0.2) * 0.25;
        float hides = 1.0 - exp(-max(much, 0.0) * away * hazeHalf[i].w * (1.0 + swells));
        lit = mix(lit, hazeColor[i], hides * (1.0 - 0.6 * shines));
    }
    return lit;
}
