Area	Decision
Entity positioning	Continuous X/Y/Z
Terrain representation initially	Sparse chunked voxels
Terrain abstraction	Simulation-owned interface
Future alternative	SDF or other continuous geometry
Terrain modification	Full volumetric modification
Physical destruction	Hybrid volume changes and discrete debris
Surface cover	Separate from underlying solid materials
Rendering	Independent of terrain storage
Frontend API	Perceived spatial observations, never raw storage

One further point: I wouldn't expose the terrain backend as part of api. It belongs inside sim. The frontend API deals in observations, not terrain queries against ground truth.