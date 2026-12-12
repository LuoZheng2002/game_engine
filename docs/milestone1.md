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

## Textured model resource management
Currently, we assume that there should be only 1 instance per model in the scene. Duplicate models will need duplicate resources.

Resource that a model needs:
* Vertex buffer and index buffer
* Texture image and sampler

Procedure of rendering a model:
1. Bind the pipeline
2. Bind the vertex buffer and index buffer
3. Bind the texture image and sampler to the pipeline
4. Call `draw_indexed` to render the model

Therefore, for the resource of a model:
* On the cpu side, we have bind groups and vertex and index buffer handles
* On the gpu side, we have corresponding resources

Currently, we do not make the model itself to have dynamic resources. Therefore, it is common practice to load the model resources to gpu and discard the cpu copy. We use eager loading regardless of whether the resource will be used.

Therefore, the runtime model resource should include:
* vertex and index buffers on the gpu
* texture image and sampler on the gpu

We load the model directly from the file system. Currently, we want our disk model format to be of a single file and can be directly deserialized through serde library.

We still need a temporary structure for the cpu representation of the model when deserializing from the disk. Then we immediately convert it to the gpu version.

For a model's transform, currently we regard it as independent of the model resource itself.

## Handedness
wgpu is left-handed while cgmath is right-handed.


# Features Implemented
* model format conversion
* mesh texturing
* camera
* instanced rendering
* depth buffer
* displays a 2D array of apples with random orientations and random spinning speed
* camera position and orientation can be controlled with keyboard and mouse, like in other game engines
