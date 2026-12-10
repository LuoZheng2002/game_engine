use crate::milestone1::vertex::Vertex;

pub struct ModelCpu {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub texture_png_bytes: Vec<u8>,
}
