// Small labels, see labels.rs, which has the letters.
uniform float labels; // how many there are
// The corner of each in the small picture, as x and 512 times y, and then four letters in each number.
uniform vec4 labelIs[LABELS];

const vec3 INK = vec3(1.0, 1.0, 0.93);

// Which of them has a mark here, or none, which is -1.
int labelled(vec3 there) {
    ivec3 mark = ivec3(there * 255.0 + 0.5);
    int number = mark.r + mark.g * 16;
    return mark.b == 1 && max(mark.r, mark.g) < 16 && number < int(labels) ? number : -1;
}

// Which one goes over a pixel of the small picture. Every other column of it has its marks, and gets back
// what lies beside them.
int unmarked(sampler2D from, ivec2 at, ivec2 size, inout vec4 near) {
    vec4 left = texelFetch(from, ivec2(max(at.x - 1, 0), at.y), 0);
    vec4 right = texelFetch(from, ivec2(min(at.x + 1, size.x - 1), at.y), 0);
    int number = labelled(near.rgb);
    if (number >= 0) {
        near = (left + right) * 0.5;
        return number;
    }
    // To the right of the last mark there is nothing more.
    return labelled(right.rgb);
}

// Whether a letter has a dot there, from the corner of the label on.
float dotted(int number, int line, vec2 from) {
    // Each letter has 5 by 7 dots of its 6 by 8.
    vec2 here = from / LETTER;
    ivec2 cell = ivec2(floor(here));
    if (cell.y != line || cell.x < 0 || cell.x >= LETTERS) return 0.0;
    ivec2 dot = ivec2((here - vec2(cell)) * vec2(6.0, 8.0));
    if (dot.x > 4 || dot.y > 6) return 0.0;
    int place = cell.y * LETTERS + cell.x;
    int letter = int(labelIs[number][1 + place / 4]) >> (6 * (3 - place % 4)) & 63;
    int rows = FONT[letter * 2 + dot.y / 4];
    int row = rows >> (5 * ((dot.y < 4 ? 3 : 6) - dot.y));
    return float(row >> (4 - dot.x) & 1);
}

// `at` is in pixels of the small picture from its upper left corner, and `fine` is how much of one
// a pixel of the window is.
vec3 written(int number, vec2 at, vec2 fine, vec3 below) {
    int corner = int(labelIs[number].x);
    vec2 from = at - vec2(corner & 511, corner >> 9);
    float much = 0.0, shade = 0.0;
    int line = from.y < LETTER.y ? 0 : 1;
    for (int i = 0; i < 16; i++) {
        vec2 here = from + (vec2(i & 3, i >> 2) - 1.5) * 0.25 * fine;
        much += dotted(number, line, here);
    }
    // Something dark around each dot, or they are lost on what is bright.
    for (int i = 0; i < 8; i++) {
        float turn = float(i) * 0.785398;
        vec2 aside = round(vec2(cos(turn), sin(turn)));
        shade = max(shade, dotted(number, line, from + aside * LETTER / vec2(6.0, 8.0)));
    }
    below *= 1.0 - 0.7 * shade;
    return mix(below, INK, much / 16.0);
}
