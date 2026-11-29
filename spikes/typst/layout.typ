#let theme = yaml("theme.yaml")
#let render(doc) = {
  set page(paper: "a4", margin: 24mm, header: align(right, text(fill: rgb(theme.accent), theme.brand)), footer: context align(right, counter(page).display("1")))
  set text(size: theme.body_size * 1pt)
  text(size: theme.heading_size * 1pt, fill: rgb(theme.accent), weight: "bold", doc.title)
  parbreak()
  for block in doc.blocks {
    if block.type == "heading" {
      heading(level: block.at("level", default: 2), block.text)
    } else if block.type == "paragraph" {
      par(block.text)
    } else {
      panic("Unsupported spike node: " + block.type)
    }
  }
}
