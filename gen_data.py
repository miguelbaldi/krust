#!/usr/bin/env python3
"""Generate a CSV file of random numeric IDs paired with random JSON attribute objects.

Usage: python3 gen_data.py [output_path] [num_lines]
Defaults: /tmp/data.csv, 25 lines.
"""

import random
import string
import sys

SYLLABLES = ["ba", "ze", "mi", "ko", "tu", "ra", "ne", "fi", "do", "va", "lu", "qui", "xor", "zen", "py", "dra"]
WORDS = ["alpha", "burst", "quiet", "zephyr", "orbit", "mellow", "crisp", "vivid", "hollow", "brisk",
         "lunar", "solar", "ember", "frost", "glint", "drift", "spark", "nimbus", "cobalt", "ivory"]


def rand_name() -> str:
    name = "".join(random.choice(SYLLABLES) for _ in range(random.randint(2, 3)))
    if random.random() < 0.4:
        name += "_" + "".join(random.choices(string.digits, k=2))
    return name


def rand_value() -> str:
    r = random.random()
    if r < 0.35:
        return random.choice(WORDS)
    if r < 0.55:
        return str(random.randint(1, 9999))
    if r < 0.75:
        return "".join(random.choices(string.ascii_lowercase, k=random.randint(4, 10)))
    if r < 0.9:
        return f"{random.random():.4f}"
    return random.choice(WORDS) + "-" + random.choice(WORDS)


def generate(num_lines: int) -> list[str]:
    if num_lines < 1:
        raise ValueError("num_lines must be >= 1")
    # Unique IDs sampled without replacement; the range expands past 999
    # so large counts can never draw forever.
    ids = random.sample(range(1, max(1000, num_lines + 1)), num_lines)
    lines = []
    for n in ids:
        attrs = {rand_name(): rand_value() for _ in range(random.randint(2, 4))}
        body = ", ".join(f'"{k}":"{v}"' for k, v in attrs.items())
        lines.append(f'{n},{{{body} }}')
    return lines


def main() -> None:
    output_path = sys.argv[1] if len(sys.argv) > 1 else "/tmp/data.csv"
    num_lines = int(sys.argv[2]) if len(sys.argv) > 2 else 25
    lines = generate(num_lines)
    with open(output_path, "w") as f:
        f.write("\n".join(lines) + "\n")
    print(f"wrote {len(lines)} lines to {output_path}")


if __name__ == "__main__":
    main()