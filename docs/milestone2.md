


* Single render target

* Mesh rendering with texture, unlit shader

* Model import and internalize (with only essentials that support unlit shader)

* Models are decoupled from each other, with no shared textures, so texture data can be embedded into the model.

* No model deformation is required.

* Model converter is a separate tool.

* Model is a render object, not a collider

* Supported game object components: rendered mesh, rigid body and collider.

* We do not need a system for spawning them yet

* We do not need resource management yet

* When clicking on an object, a gizmos is shown for translating the object. The arrows can be dragged to move the object.

* After pressing a button, the simulation will start and the objects will fall.
