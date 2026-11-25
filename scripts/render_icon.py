"""Original ChatNest mark: three chat bubbles, not a window pane."""

from PIL import Image, ImageDraw


def bubble(draw: ImageDraw.ImageDraw, box, fill) -> None:
    draw.ellipse(box, fill=fill)


def main() -> None:
    size = 1024
    image = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    draw.rounded_rectangle((48, 48, 976, 976), radius=230, fill=(20, 19, 18, 255))
    bubble(draw, (168, 300, 640, 772), (240, 167, 58, 255))
    bubble(draw, (500, 168, 860, 528), (255, 214, 150, 255))
    bubble(draw, (548, 536, 888, 876), (95, 211, 154, 255))
    ink = (27, 19, 5, 255)
    for x in (292, 392, 492):
        bubble(draw, (x, 478, x + 62, 540), ink)
    image.save("app-icon.png")
    print("wrote app-icon.png")


if __name__ == "__main__":
    main()
