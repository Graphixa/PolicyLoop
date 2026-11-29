#import "layout.typ": render
#render((
  title: "Synthetic pagination fixture",
  blocks: range(1, 101).map(i => (
    type: "paragraph",
    text: "Synthetic paragraph " + str(i) + ". This document tests repeated page furniture and flowing content. No clinical information is included.",
  )),
))
