#import "layout.typ": render
#render((
  title: "Synthetic table fixture",
  blocks: ((
    type: "table",
    headers: ("Record identifier", "Synthetic responsibility"),
    rows: range(1, 101).map(i => (
      "Record " + str(i),
      "Synthetic responsibility for record " + str(i) + ". No clinical information.",
    )),
  ),),
))
