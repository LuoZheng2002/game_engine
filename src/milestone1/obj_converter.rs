use std::{
    io::{BufReader, Cursor},
    path::{Path, PathBuf},
};

use crate::milestone1::{model::ModelCpu, vertex::Vertex};

pub fn obj_to_model_cpu(obj_path: impl Into<PathBuf>) -> ModelCpu {
    let obj_path = obj_path.into();
    let obj_text = std::fs::read_to_string(&obj_path)
        .map_err(|e| format!("Failed to read file: {:?}", obj_path))
        .unwrap();
    let obj_cursor = Cursor::new(obj_text);
    let mut obj_reader = BufReader::new(obj_cursor);
    let obj_parent_dir = obj_path.parent().unwrap();

    let (models, obj_materials) = tobj::load_obj_buf(
        &mut obj_reader,
        &tobj::LoadOptions {
            triangulate: true,
            single_index: true,
            ..Default::default()
        },
        |p| {
            let relative_path = obj_parent_dir.join(p);
            let mat_text = std::fs::read_to_string(&relative_path)
                .map_err(|e| format!("Failed to read material file: {:?}", relative_path))
                .unwrap();
            tobj::load_mtl_buf(&mut BufReader::new(Cursor::new(mat_text)))
        },
    )
    .unwrap();
    let obj_materials = obj_materials.unwrap();

    // let mut materials = Vec::new();
    assert!(obj_materials.len() > 0);
    if obj_materials.len() >= 2 {
        println!("Warning: material count greater than 1");
    }
    let material = &obj_materials[0];
    let diffuse_texture_path = obj_parent_dir.join(material.diffuse_texture.as_ref().unwrap());
    let diffuse_texture_content = std::fs::read(&diffuse_texture_path)
        .map_err(|e| format!("Failed to read file: {:?}", diffuse_texture_path))
        .unwrap();

    assert!(models.len() > 0);
    if models.len() >= 2 {
        println!("Warning: mesh count greater than 1");
    }
    let model = &models[0];

    let coords = model
        .mesh
        .positions
        .chunks_exact(3)
        .zip(model.mesh.normals.chunks_exact(3))
        .zip(model.mesh.texcoords.chunks_exact(2));
    let vertices = coords
        .map(|((position, normals), texcoords)| Vertex {
            position: [position[0], position[1], position[2]],
            tex_coords: [texcoords[0], 1.0 - texcoords[1]],
            // normal: if normals.is_empty() {
            //     [0.0, 0.0, 0.0]
            // } else {
            //     [normals[0], normals[1], normals[2]]
            // },
        })
        .collect::<Vec<_>>();
    let indices = model
        .mesh
        .indices
        .iter()
        .map(|i| *i as u16)
        .collect::<Vec<_>>();

    // let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
    //     label: Some(&format!("{:?} Vertex Buffer", file_name)),
    //     contents: bytemuck::cast_slice(&vertices),
    //     usage: wgpu::BufferUsages::VERTEX,
    // });
    // let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
    //     label: Some(&format!("{:?} Index Buffer", file_name)),
    //     contents: bytemuck::cast_slice(&m.mesh.indices),
    //     usage: wgpu::BufferUsages::INDEX,
    // });

    // let mesh = model::Mesh {
    //     name: file_name.to_string(),
    //     vertex_buffer,
    //     index_buffer,
    //     num_elements: m.mesh.indices.len() as u32,
    //     material: m.mesh.material_id.unwrap_or(0),
    // };
    ModelCpu {
        vertices,
        indices,
        texture_png_bytes: diffuse_texture_content,
    }
}
