use anyhow::{Context, Result};
use beam::Shader;

/// Draws a mesh of rectangles as they are, wherever the camera is.
pub fn flat() -> Result<Shader> {
    beam::load_shader_from_memory(
        Some(include_str!("flat.vert")),
        Some(include_str!("flat.frag")),
    )
    .context("the shader for what is flat did not compile")
}
