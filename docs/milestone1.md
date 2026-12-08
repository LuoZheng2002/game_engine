In this milestone, the application will launch a window that displays one 3D textured mesh with unlit shader.

# Window creation and render target binding

We use the `winit` crate to create the:
* window,
* render loop,
* render target.

We implement the event loop by implementing the `ApplicationHandler` trait for our `App` struct.

`ApplicationHandler` has methods `resumed`, `window_event` and `user_event`.

We have to handle `RedrawRequested` events in order to display the window properly.

# WGPU
- Camera with view/projection matrices and a screen→world ray helper.
- Scene objects with a transform (position/rotation/scale) and a model matrix.
- Unlit mesh pipeline that can also draw a solid color (e.g. a 1×1 white texture or a color uniform).
