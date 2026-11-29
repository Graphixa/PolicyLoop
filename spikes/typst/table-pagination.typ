#import "layout.typ": theme
#set page(paper: "a4", margin: 24mm,
  header: align(right, text(fill: rgb(theme.accent), theme.brand)),
  footer: context align(right, counter(page).display("1")))
#set text(size: theme.body_size * 1pt)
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
