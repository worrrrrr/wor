import struct
w = h = 32
pixels = bytes([0x17, 0x11, 0x0d, 0xff]) * (w * h)
header = struct.pack('<IiiHHIIiiII', 40, w, h * 2, 1, 32, 0, w * h * 4, 0, 0, 0, 0)
mask = bytes(w * h // 8)
image = header + pixels + mask
entry = struct.pack('<BBBBHHII', w, h, 0, 0, 1, 32, len(image), 22)
ico = struct.pack('<HHH', 0, 1, 1) + entry + image
open('icon.ico', 'wb').write(ico)
