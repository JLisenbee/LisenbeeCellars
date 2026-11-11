import qrcode
import os
from PIL import Image, ImageFont, ImageDraw, ImageOps

def make_label(output_file: str, name: str, style: str, abv: float, ibu: int, guest_recipe: bool = False, brew_date: str = "", flavor_text: str = None, url: str = None):
    HEIGHT = 400
    WIDTH = int(HEIGHT * 0.825)
    BLACK= (0, 0, 0)
    LOGO_COLOR = (75, 75, 75)

    # Make QR Code an save
    if url:
        qr = qrcode.QRCode(border=0)
        qr.add_data(url)
        qr.make()
        img_qr = qr.make_image(fill_color=BLACK)
        img_qr.save("qr.png", "png")

    # Load background image and QR
    lbl = Image.open("label_template.png").convert("RGB")
    lbl = lbl.resize((WIDTH, HEIGHT), Image.Resampling.NEAREST)
    if url:
        qr = Image.open("qr.png")
        qr = qr.resize((int(HEIGHT*0.375), int(HEIGHT*0.375)), Image.Resampling.NEAREST)

    # Write Text
    tfont = ImageFont.truetype("./fonts/georgia.ttf", size=36)
    ifont = ImageFont.truetype("./fonts/georgiai.ttf", size=18)
    gfont = ImageFont.truetype("./fonts/georgiai.ttf", size=12)
    lfont = ImageFont.truetype("./fonts/AUGUSTUS.TTF", size=36)
    d = ImageDraw.Draw(lbl)
    d.text((WIDTH * 0.5, HEIGHT * 0.07), name, fill=BLACK, anchor="mm", align="center", font=tfont)
    d.text((WIDTH * 0.5, HEIGHT * 0.18), style, fill=BLACK, anchor="mm", align="center", font=ifont)
    d.text((WIDTH * 0.5, HEIGHT * 0.23), f"{abv}% ABV, {ibu} IBU", fill=BLACK, anchor="mm", align="center", font=ifont)
    if guest_recipe:
        d.text((WIDTH * 0.5, HEIGHT * 0.31), "Note: The recipe for this beer was designed by someone else", fill=BLACK, anchor="mm", align="center", font=gfont)
    elif flavor_text:
        d.multiline_text((WIDTH * 0.5, HEIGHT * 0.31), flavor_text, fill=BLACK, anchor="mm", align="center", font=gfont)

    # Write Label
    if url:
        d.text((WIDTH * 0.5, HEIGHT * 0.80), "Scan above to see the recipe for this beer and more!", fill=BLACK, anchor="mm", align="center", font=gfont)
        lbl.paste(qr, (int((WIDTH / 2.0) - 75), int(HEIGHT * 0.38)))
    
    d.text((WIDTH * 0.5, HEIGHT * 0.84), f"Brewed On: {brew_date}", fill=BLACK, anchor="mm", align="center", font=gfont)
    d.text((WIDTH * 0.5, HEIGHT * 0.95), "BASEMENT BEER", fill=LOGO_COLOR, anchor="mm", align="center", font=lfont)


    lbl.save(output_file)

os.chdir("labels")
make_label(output_file="german_immigrant_2026.png",
            name="German Immigrant",
            style="Pseudo-Pilsner (Blonde Ale)", 
            abv=3.9,
            ibu=17,
            guest_recipe=False,
            brew_date="9/12/2026",
            flavor_text="Double the flavor in half the time.",
            url="https://jlisenbee.github.io/LisenbeeCellars/#GermanImmigrant")