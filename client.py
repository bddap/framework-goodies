#!/usr/bin/env python3
import math
import socket
import time

from noise import pnoise3  # This is the Perlin noise function.

# You’ll need the "noise" package for Perlin noise:
#   pip install noise
# Then you can run this code as usual.


WIDTH = 9
HEIGHT = 34
DEST = ("127.0.0.1", 5050)  # change if daemon runs elsewhere
FRAME_DELAY = 0.05  # seconds


def make_frame(t):
    """
    Generate a pretty, slow-scrolling Perlin noise pattern.

    We treat x and y as scrolling around a large circle (offset_x, offset_y),
    while z increments continuously.
    """
    frame = [[0 for _ in range(HEIGHT)] for _ in range(WIDTH)]

    # These govern how smoothly (or wildly) our noise changes.
    # Tweak them to taste!
    noise_scale = (
        0.12  # Larger -> coarser patterns; smaller -> finer, more detailed patterns
    )
    circle_radius = 50.0
    circle_period = 60.0

    # We'll animate offsets around a circle over time
    offset_x = math.cos(t / circle_period * 2 * math.pi) * circle_radius
    offset_y = math.sin(t / circle_period * 2 * math.pi) * circle_radius

    # pnoise3(x, y, z) returns a value in [-1, 1].
    # We'll stretch that to [0, 255].
    for x in range(WIDTH):
        for y in range(HEIGHT):
            # The positions we feed into Perlin noise.
            nx = (x + offset_x) * noise_scale
            ny = (y + offset_y) * noise_scale
            nz = t * 0.1  # let z move forward in time

            # can we apply a graded intensity instead of 1 bit? would be cool
            intensity = int(pnoise3(nx, ny, nz) > 0.0)
            frame[x][y] = intensity
    return frame


def frame_to_bytes(frame):
    # Flatten column-major order (x changes slowest) to match daemon’s indexing
    # index = x + WIDTH * y
    data = bytearray(WIDTH * HEIGHT)
    for x in range(WIDTH):
        for y in range(HEIGHT):
            data[x + WIDTH * y] = frame[x][y]
    return bytes(data)


def main():
    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    while True:
        frame = make_frame(time.time())
        payload = frame_to_bytes(frame)
        sock.sendto(payload, DEST)
        time.sleep(FRAME_DELAY)


if __name__ == "__main__":
    main()
