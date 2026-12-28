### fix(canvas): the edge being drawn ends at the pointer, not beside it

- While dragging a connector the preview curve used the opposite side's normal at the free end too, bending the line into an S shape that swung over neighbouring cards.
- The preview now leaves along the dragged side's normal and ends straight at the pointer (`edge_preview` in `silica-canvas`).
