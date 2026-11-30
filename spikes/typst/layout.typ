#let theme = yaml("theme.yaml")
#let page-layout(body) = {
  set page(paper: "a4", margin: 24mm,
    header: grid(columns: (1fr, 1fr), image("logo.svg", height: 8mm), align(right, text(fill: rgb(theme.accent), theme.brand))),
    footer: context align(right, counter(page).display("1")))
  set text(font: "Libertinus Serif", size: theme.body_size * 1pt)
  body
}
#let render(doc) = {
  show: page-layout
  text(size: theme.heading_size * 1pt, fill: rgb(theme.accent), weight: "bold", doc.title)
  parbreak()
  for block in doc.blocks {
    if block.type == "heading" {
      heading(level: block.at("level", default: 2), block.text)
    } else if block.type == "paragraph" {
      par(block.text)
    } else if block.type == "table" {
      table(
        columns: block.headers.len(),
        inset: 6pt,
        table.header(..block.headers),
        ..block.rows.flatten(),
      )
    } else {
      panic("Unsupported spike node: " + block.type)
    }
  }
}
