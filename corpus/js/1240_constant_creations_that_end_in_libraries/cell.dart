class Cell {
  final int depth;
  final Cell? below;
  const Cell(this.depth)
      : below = depth == 0 ? null : (depth == 1 ? const Cell(0) : const Cell(1));
}
