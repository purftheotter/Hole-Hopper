use sdl2::pixels::Color;

pub const fn to_gfx(color: Color) -> Color {
    Color::RGBA(color.a, color.b, color.g, color.r)
}
