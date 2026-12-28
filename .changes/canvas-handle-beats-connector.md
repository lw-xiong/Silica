### fix(canvas): a selected card's resize handles win over the connector dots

- On a selected card the four side-midpoint resize handles and the four connector dots sit on the same points, and the connector check ran first — dragging any side of a selected card drew an edge instead of resizing it (only the corners resized).
- Handles are now checked first, and the connector dot is skipped for the single selected card, so a selected card resizes from all eight handles and an unselected hovered card still connects from its dots.
