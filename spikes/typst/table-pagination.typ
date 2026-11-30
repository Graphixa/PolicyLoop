#import "layout.typ": page-layout
#show: page-layout
= Synthetic table fixture
#table(
  columns: (1fr, 3fr),
  inset: 6pt,
  table.header([Record identifier], [Synthetic responsibility]),
  ..range(1, 101).map(i => (
    [Record #i],
    [Synthetic responsibility for record #i. No clinical information.],
  )).flatten(),
)
