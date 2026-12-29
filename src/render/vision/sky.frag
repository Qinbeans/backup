// The sky, which the fog does not hide.
in vec2 fragTexCoord;
in vec4 fragColor;

uniform sampler2D texture0;
uniform vec4 colDiffuse;

out vec4 color;

void main() {
    vec3 light = texture(texture0, fragTexCoord).rgb * colDiffuse.rgb * fragColor.rgb;
    if (thermal > 0.0) light = warm(AIR * 0.4);
    else if (gain > 0.0) light = amplified(light);
    color = vec4(light, 1.0);
}
