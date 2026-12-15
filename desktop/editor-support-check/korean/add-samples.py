"""Add Korean sample lines to a scratch copy of the Dioxus demo's text.rs.

    python3 -I korean/add-samples.py PATH/TO/crates/demo/src/text.rs

Never run against the spike branch itself. Lines: open syllables only (no final
consonant), closed syllables only (with a final consonant), and ordinary words.
"""
import sys

LINES = '''    ("ko-open", "ko", "ltr", "가 나 다 라 마 바 사 아 자 하 세 요 시 니 개 의 가나다라마바사"),
    ("ko-closed", "ko", "ltr", "각 난 닫 랄 맘 밥 삿 앙 잦 한 국 텍 험 입 읽 값 닭 각난닫랄맘밥삿"),
    ("ko-mixed", "ko", "ltr", "대한민국 서울특별시 하늘 바다 사랑해요 감사합니다 고마워"),
'''

path = sys.argv[1]
src = open(path, encoding="utf-8").read()
if '"ko-open"' not in src:
    marker = '    ("devanagari",'
    assert marker in src
    src = src.replace(marker, LINES + marker, 1)
    open(path, "w", encoding="utf-8").write(src)
print("ok")
