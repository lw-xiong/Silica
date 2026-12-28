### fix(canvas): a new connection attaches to the target side facing its source

- Releasing a connector drag on the middle of another card picked the target side from the drop point alone, so a drop on the centre of a card to the right of the source attached to its right side and the edge wrapped around/over the card.
- The target end now uses the side of the target facing the source anchor, so an edge leaves the chosen side and arrives at the near side of the target.
