from PIL import Image, ImageDraw, ImageFilter


SIZE = 1024
USE_TILE_BACKGROUND = True


def lerp(a, b, t):
    return int(a + (b - a) * t)


def hex_to_rgb(value):
    value = value.lstrip("#")
    return tuple(int(value[i : i + 2], 16) for i in (0, 2, 4))


def rounded_mask(size, radius):
    scale = 4
    scaled_size = size * scale
    scaled_radius = radius * scale
    mask = Image.new("L", (scaled_size, scaled_size), 0)
    draw = ImageDraw.Draw(mask)
    draw.rectangle((scaled_radius, 0, scaled_size - scaled_radius, scaled_size), fill=255)
    draw.rectangle((0, scaled_radius, scaled_size, scaled_size - scaled_radius), fill=255)
    draw.ellipse((0, 0, scaled_radius * 2, scaled_radius * 2), fill=255)
    draw.ellipse((scaled_size - scaled_radius * 2, 0, scaled_size, scaled_radius * 2), fill=255)
    draw.ellipse((0, scaled_size - scaled_radius * 2, scaled_radius * 2, scaled_size), fill=255)
    draw.ellipse(
        (
            scaled_size - scaled_radius * 2,
            scaled_size - scaled_radius * 2,
            scaled_size,
            scaled_size,
        ),
        fill=255,
    )
    mask = mask.resize((size, size), Image.Resampling.LANCZOS)
    for point in ((0, 0), (size - 1, 0), (0, size - 1), (size - 1, size - 1)):
        mask.putpixel(point, 0)
    return mask


def gradient_square():
    top_left = hex_to_rgb("#111827")
    top_right = hex_to_rgb("#125e77")
    bottom_left = hex_to_rgb("#0f766e")
    bottom_right = hex_to_rgb("#f59e0b")

    img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    px = img.load()
    for y in range(SIZE):
        fy = y / (SIZE - 1)
        for x in range(SIZE):
            fx = x / (SIZE - 1)
            top = tuple(lerp(top_left[i], top_right[i], fx) for i in range(3))
            bottom = tuple(lerp(bottom_left[i], bottom_right[i], fx) for i in range(3))
            color = tuple(lerp(top[i], bottom[i], fy) for i in range(3))
            px[x, y] = (*color, 255)

    mask = rounded_mask(SIZE, 224)
    img.putalpha(mask)
    return img


def add_shadow(base, box, radius, blur, alpha):
    layer = Image.new("RGBA", base.size, (0, 0, 0, 0))
    draw = ImageDraw.Draw(layer)
    draw.rounded_rectangle(box, radius=radius, fill=(0, 0, 0, alpha))
    layer = layer.filter(ImageFilter.GaussianBlur(blur))
    base.alpha_composite(layer)


def add_polygon_shadow(base, points, blur, alpha, offset=(18, 22)):
    layer = Image.new("RGBA", base.size, (0, 0, 0, 0))
    draw = ImageDraw.Draw(layer)
    shifted = [(x + offset[0], y + offset[1]) for x, y in points]
    draw.polygon(shifted, fill=(0, 0, 0, alpha))
    layer = layer.filter(ImageFilter.GaussianBlur(blur))
    base.alpha_composite(layer)


def draw_icon():
    img = gradient_square() if USE_TILE_BACKGROUND else Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    # Soft inner highlight.
    if USE_TILE_BACKGROUND:
        highlight = Image.new("RGBA", img.size, (0, 0, 0, 0))
        hdraw = ImageDraw.Draw(highlight)
        hdraw.ellipse((-220, -260, 780, 620), fill=(255, 255, 255, 34))
        hdraw.ellipse((420, 450, 1280, 1260), fill=(255, 255, 255, 20))
        img.alpha_composite(highlight)

    # Copied sheets.
    add_shadow(img, (240, 218, 648, 754), 72, 34, 80)
    draw.rounded_rectangle((226, 198, 630, 718), radius=72, fill=(255, 255, 255, 58))
    draw.rounded_rectangle((254, 226, 658, 746), radius=72, outline=(255, 255, 255, 68), width=8)

    add_shadow(img, (318, 276, 766, 808), 82, 38, 110)
    draw.rounded_rectangle((302, 252, 748, 784), radius=82, fill=(248, 253, 255, 242))
    draw.rounded_rectangle((302, 252, 748, 784), radius=82, outline=(255, 255, 255, 180), width=8)

    # Content guide lines on the front sheet.
    for y, width, alpha in [(374, 230, 80), (448, 300, 62), (522, 254, 56)]:
        draw.rounded_rectangle((392, y, 392 + width, y + 26), radius=13, fill=(15, 23, 42, alpha))

    # Pilot route: node, arc, and cursor arrow.
    cyan = (20, 184, 166, 255)
    gold = (245, 158, 11, 255)
    navy = (15, 23, 42, 255)

    draw.ellipse((382, 632, 452, 702), fill=cyan)
    draw.ellipse((402, 652, 432, 682), fill=(255, 255, 255, 235))

    route_layer = Image.new("RGBA", img.size, (0, 0, 0, 0))
    rdraw = ImageDraw.Draw(route_layer)
    rdraw.arc((408, 458, 760, 798), start=206, end=337, fill=(20, 184, 166, 230), width=30)
    route_layer = route_layer.filter(ImageFilter.GaussianBlur(0.25))
    img.alpha_composite(route_layer)

    # Navigation cursor/arrow as the action cue.
    arrow = [(672, 454), (824, 820), (666, 756), (598, 914), (530, 884), (598, 728), (454, 654)]
    if USE_TILE_BACKGROUND:
        add_shadow(img, (458, 450, 834, 918), 42, 20, 92)
    else:
        add_polygon_shadow(img, arrow, blur=24, alpha=98)
    draw.polygon(arrow, fill=gold)
    draw.line(arrow + [arrow[0]], fill=(255, 255, 255, 160), width=8, joint="curve")
    draw.polygon([(650, 560), (724, 740), (642, 706), (604, 792), (570, 778), (610, 690), (536, 650)], fill=(255, 224, 151, 130))

    # Tiny CP anchor hidden at larger sizes, absent from small-size readability.
    draw.rounded_rectangle((350, 300, 454, 348), radius=24, fill=navy)
    draw.text((379, 306), "C", fill=(255, 255, 255, 245))

    if USE_TILE_BACKGROUND:
        # Later highlights and shadows can paint outside the rounded app tile.
        # Reapply the tile mask as the last step so the exported icon has true
        # transparent corners.
        final_mask = rounded_mask(SIZE, 224)
        current_alpha = img.getchannel("A")
        img.putalpha(Image.composite(current_alpha, Image.new("L", img.size, 0), final_mask))
    else:
        # The transparent variant should read as an app icon, not a small
        # object floating in a large square. Scale the composed subject to
        # leave a tight but comfortable export margin.
        bbox = img.getbbox()
        if bbox:
            subject = img.crop(bbox)
            max_extent = 1180
            scale = min(max_extent / subject.width, max_extent / subject.height)
            new_size = (round(subject.width * scale), round(subject.height * scale))
            subject = subject.resize(new_size, Image.Resampling.LANCZOS)
            temp_size = (max(SIZE, new_size[0]), max(SIZE, new_size[1]))
            enlarged = Image.new("RGBA", temp_size, (0, 0, 0, 0))
            offset = ((temp_size[0] - new_size[0]) // 2, (temp_size[1] - new_size[1]) // 2)
            enlarged.alpha_composite(subject, offset)
            crop_left = (temp_size[0] - SIZE) // 2
            crop_top = (temp_size[1] - SIZE) // 2
            enlarged = enlarged.crop((crop_left, crop_top, crop_left + SIZE, crop_top + SIZE))
            pixels = enlarged.load()
            for point in ((0, 0), (SIZE - 1, 0), (0, SIZE - 1), (SIZE - 1, SIZE - 1)):
                pixels[point] = (0, 0, 0, 0)
            img = enlarged

    return img


def main():
    img = draw_icon()
    img.save("src-tauri/icons/icon.png")
    img.save("src-tauri/icons/icon-512.png")

    sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    img.save("src-tauri/icons/icon.ico", sizes=sizes)


if __name__ == "__main__":
    main()
