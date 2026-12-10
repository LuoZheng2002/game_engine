In this milestone, the application will launch a window that displays one 3D textured mesh with unlit shader.
# Notes
## Window creation and render target binding

We use the `winit` crate to create the:
* window,
* render loop,
* render target.

We implement the event loop by implementing the `ApplicationHandler` trait for our `App` struct.

`ApplicationHandler` has methods `resumed`, `window_event` and `user_event`.

We have to handle `RedrawRequested` events in order to display the window properly.

## WGPU surface texture
`instance`: creates `Adapter` and `Surface`
`adapter`: handle for our actual graphics card, used to create `Device` and `Queue`.

When the window is resized, we call `surface.configure` to update the render target size.

During rendering, we call `surface.get_current_texture` to get the surface texture, and create its view through `SurfaceTexture.texture.create_view`.

Then we create the `encoder` and call `encoder.begin_render_pass` to start the render pass. We pass the surface texture view to the `color_attachments` field.

Finally, we call `queue.submit` and `queue.present`.


- Camera with view/projection matrices and a screen→world ray helper.
- Scene objects with a transform (position/rotation/scale) and a model matrix.
- Unlit mesh pipeline that can also draw a solid color (e.g. a 1×1 white texture or a color uniform).

## WGPU pipeline
* WGSL: vertex and fragment shaders
* Vertex shader must output a @builtin(position): vec4<f32> position value
* Fragment shader must output a @location(0) vec4<f32> color value
* Vertex shader can take in @builtin(vertex_index): u32
* Fragment shader takes in exactly what the vertex shader outputs
* Shader object created through `device.create_shader_module`
* To create a render pipeline, we need `render_pipeline_layout`, vertex, fragment, primitive and depth stencil.

* Reason for bind group: resources change at different frequencies (frame, pass, material, object)

| Group         | Resources                                  | Update or binding frequency |
|---------------|--------------------------------------------|-----------------------------|
| 0 — Global    | Camera, time, lighting                     | Per frame                   |
| 1 — Pass      | Shadow maps, environment textures          | Per pass                    |
| 2 — Material  | Textures, samplers, material properties    | Per material                |
| 3 — Object    | Model matrix, object properties            | Per object                  |

| Group | Responsibility | Example resources |
|---|---|---|
| 0 | Scene | Camera, global lighting, time |
| 1 | Render pass | Shadow maps, environment maps, pass parameters |
| 2 | Material | Albedo, normal map, roughness, samplers |
| 3 | Object | Transform, animation, object ID |


For now, we set the unlit material to only contain the texture image.
One model should have its unique vertices and texture image. No mesh or texture should be shared across models.

Currently we only consider one piece of mesh per model, and one texture image per model.

For the bind group, currently texture and vertex should have the same update frequency, but we still separate them into different groups.

* We use `device.create_buffer_init` to create the vertex buffer.
* We use `VertexBufferLayout` to define the vertex buffer layout.

# Features Implemented
* model format conversion
* mesh texturing
* depth buffer
