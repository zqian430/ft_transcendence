# 3D models: the mask colour

One model per unit or building, shared by all the elements. The zones that take the colour of the
owner's element are painted in the mask colour:

**magenta, `#FF00FF` (255, 0, 255)**

- Use it only on these zones: the shader (#160) replaces it with the colour of the element.
- Keep it flat: no shading, no gradient, no transparency, or the shader will not find it.
- The rest of the model keeps its natural colours.
- In Blockbench, a 16x16 texture filled with `#FF00FF` and applied to the faces is enough:
  see the `mask` texture of `tower/tour_attaque.bbmodel`.
