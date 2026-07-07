#!/usr/bin/env python3
"""
NAOKO-CORE - თანამედროვე პრეზენტაცია ბაკალავრიატის დიპლომისთვის
Modern Georgian Presentation Generator for Bachelor Thesis
"""

from pptx import Presentation
from pptx.util import Inches, Pt
from pptx.enum.text import PP_ALIGN, MSO_ANCHOR
from pptx.dml.color import RGBColor
from pptx.enum.shapes import MSO_SHAPE

# თანამედროვე ფერების პალიტრა / Modern Color Palette
COLORS = {
    'primary': RGBColor(37, 99, 235),      # Modern Blue
    'secondary': RGBColor(99, 102, 241),   # Indigo
    'accent': RGBColor(244, 114, 182),     # Pink
    'success': RGBColor(34, 197, 94),      # Green
    'warning': RGBColor(251, 146, 60),     # Orange
    'dark': RGBColor(15, 23, 42),          # Dark Blue
    'light': RGBColor(248, 250, 252),      # Light Gray
    'white': RGBColor(255, 255, 255),
    'gradient_start': RGBColor(59, 130, 246),
    'gradient_end': RGBColor(147, 51, 234),
}

def add_modern_background(slide, color_start, color_end):
    """დაამატე თანამედროვე გრადიენტიანი ფონი"""
    # Add gradient background shape
    background = slide.shapes.add_shape(
        MSO_SHAPE.RECTANGLE,
        0, 0,
        Inches(10),
        Inches(7.5)
    )

    # Move to back
    slide.shapes._spTree.remove(background._element)
    slide.shapes._spTree.insert(2, background._element)

    # Set gradient fill
    fill = background.fill
    fill.gradient()
    fill.gradient_angle = 45

    fill.gradient_stops[0].color.rgb = color_start
    fill.gradient_stops[1].color.rgb = color_end

    background.line.fill.background()

def add_decorative_shapes(slide):
    """დაამატე დეკორატიული ელემენტები"""
    # Top right circle
    circle = slide.shapes.add_shape(
        MSO_SHAPE.OVAL,
        Inches(8.5), Inches(-0.5),
        Inches(2), Inches(2)
    )
    circle.fill.solid()
    circle.fill.fore_color.rgb = COLORS['accent']
    circle.fill.transparency = 0.7
    circle.line.fill.background()

    # Bottom left shape
    shape = slide.shapes.add_shape(
        MSO_SHAPE.ROUNDED_RECTANGLE,
        Inches(-0.3), Inches(6.5),
        Inches(2), Inches(2)
    )
    shape.fill.solid()
    shape.fill.fore_color.rgb = COLORS['secondary']
    shape.fill.transparency = 0.6
    shape.line.fill.background()

def create_title_slide(prs):
    """მთავარი სლაიდი"""
    slide = prs.slides.add_slide(prs.slide_layouts[6])

    # Modern gradient background
    add_modern_background(slide, COLORS['gradient_start'], COLORS['gradient_end'])

    # Main title with shadow
    title_box = slide.shapes.add_textbox(Inches(1), Inches(2.2), Inches(8), Inches(1.2))
    title_frame = title_box.text_frame
    title_frame.text = "NAOKO-CORE"

    p = title_frame.paragraphs[0]
    p.font.size = Pt(66)
    p.font.bold = True
    p.font.color.rgb = COLORS['white']
    p.alignment = PP_ALIGN.CENTER

    # Add shadow effect
    title_box.shadow.inherit = False

    # Subtitle
    subtitle_box = slide.shapes.add_textbox(Inches(1.5), Inches(3.6), Inches(7), Inches(1))
    subtitle_frame = subtitle_box.text_frame
    subtitle_frame.text = "მრავალმოდალური AI ასისტენტი\nთემატური მეხსიერების არქიტექტურით"

    for paragraph in subtitle_frame.paragraphs:
        paragraph.font.size = Pt(22)
        paragraph.font.color.rgb = COLORS['white']
        paragraph.alignment = PP_ALIGN.CENTER
        paragraph.space_after = Pt(8)

    # Author info with modern styling
    author_box = slide.shapes.add_shape(
        MSO_SHAPE.ROUNDED_RECTANGLE,
        Inches(3), Inches(5.3),
        Inches(4), Inches(1.3)
    )
    author_box.fill.solid()
    author_box.fill.fore_color.rgb = RGBColor(255, 255, 255)
    author_box.fill.transparency = 0.15
    author_box.line.fill.background()

    author_text = author_box.text_frame
    author_text.text = "სოსო ტაბიძე\nბაკალავრიატის ნაშრომი\n2026"

    for paragraph in author_text.paragraphs:
        paragraph.font.size = Pt(18)
        paragraph.font.color.rgb = COLORS['white']
        paragraph.alignment = PP_ALIGN.CENTER

def create_content_slide(prs, title, emoji=""):
    """შექმენი კონტენტის სლაიდი თანამედროვე დიზაინით"""
    slide = prs.slides.add_slide(prs.slide_layouts[6])

    # Light background
    background = slide.shapes.add_shape(
        MSO_SHAPE.RECTANGLE,
        0, 0, Inches(10), Inches(7.5)
    )
    slide.shapes._spTree.remove(background._element)
    slide.shapes._spTree.insert(2, background._element)
    background.fill.solid()
    background.fill.fore_color.rgb = RGBColor(250, 251, 255)
    background.line.fill.background()

    # Header bar with gradient
    header = slide.shapes.add_shape(
        MSO_SHAPE.ROUNDED_RECTANGLE,
        Inches(0.5), Inches(0.4),
        Inches(9), Inches(0.8)
    )
    header.fill.gradient()
    header.fill.gradient_angle = 90
    header.fill.gradient_stops[0].color.rgb = COLORS['primary']
    header.fill.gradient_stops[1].color.rgb = COLORS['secondary']
    header.line.fill.background()

    # Title text
    title_frame = header.text_frame
    title_frame.vertical_anchor = MSO_ANCHOR.MIDDLE
    title_frame.text = f"{emoji} {title}" if emoji else title

    p = title_frame.paragraphs[0]
    p.font.size = Pt(28)
    p.font.bold = True
    p.font.color.rgb = COLORS['white']
    p.alignment = PP_ALIGN.CENTER

    # Add decorative elements
    add_decorative_shapes(slide)

    return slide

def add_bullet_list(slide, items, start_top=1.5):
    """დაამატე bullet list-ი თანამედროვე სტილით"""
    # Content box with rounded corners
    content_box = slide.shapes.add_shape(
        MSO_SHAPE.ROUNDED_RECTANGLE,
        Inches(0.8), Inches(start_top),
        Inches(8.4), Inches(5.3)
    )
    content_box.fill.solid()
    content_box.fill.fore_color.rgb = COLORS['white']
    content_box.line.color.rgb = RGBColor(226, 232, 240)
    content_box.line.width = Pt(1.5)

    # Text frame
    text_frame = content_box.text_frame
    text_frame.word_wrap = True
    text_frame.margin_left = Inches(0.3)
    text_frame.margin_right = Inches(0.3)
    text_frame.margin_top = Inches(0.2)

    for i, item in enumerate(items):
        if i == 0:
            p = text_frame.paragraphs[0]
        else:
            p = text_frame.add_paragraph()

        p.text = item['text']
        p.font.size = Pt(item.get('size', 16))
        p.level = item.get('level', 0)
        p.space_after = Pt(item.get('space', 6))

        # Color coding
        if item.get('header', False):
            p.font.bold = True
            p.font.size = Pt(20)
            p.font.color.rgb = COLORS['primary']
        elif item.get('success', False):
            p.font.color.rgb = COLORS['success']
        elif item.get('warning', False):
            p.font.color.rgb = COLORS['warning']
        else:
            p.font.color.rgb = COLORS['dark']

def add_stats_box(slide, stats):
    """დაამატე სტატისტიკის ბოქსები"""
    box_width = 2.5
    box_height = 1.2
    spacing = 0.3
    start_left = 1.2
    top = 5.5

    colors = [COLORS['success'], COLORS['primary'], COLORS['warning']]

    for i, stat in enumerate(stats):
        left = start_left + (box_width + spacing) * i

        # Box
        box = slide.shapes.add_shape(
            MSO_SHAPE.ROUNDED_RECTANGLE,
            Inches(left), Inches(top),
            Inches(box_width), Inches(box_height)
        )
        box.fill.solid()
        box.fill.fore_color.rgb = colors[i % 3]
        box.line.fill.background()

        # Value
        text_frame = box.text_frame
        text_frame.clear()

        p1 = text_frame.paragraphs[0]
        p1.text = stat['value']
        p1.font.size = Pt(32)
        p1.font.bold = True
        p1.font.color.rgb = COLORS['white']
        p1.alignment = PP_ALIGN.CENTER

        # Label
        p2 = text_frame.add_paragraph()
        p2.text = stat['label']
        p2.font.size = Pt(12)
        p2.font.color.rgb = COLORS['white']
        p2.alignment = PP_ALIGN.CENTER

def create_presentation():
    prs = Presentation()
    prs.slide_width = Inches(10)
    prs.slide_height = Inches(7.5)

    # Slide 1: Title
    create_title_slide(prs)

    # Slide 2: პრობლემის განსაზღვრა
    slide = create_content_slide(prs, "პრობლემის განსაზღვრა", "🎯")
    add_bullet_list(slide, [
        {'text': 'არსებული გამოწვევები:', 'header': True},
        {'text': ''},
        {'text': '❌ ტრადიციული AI ასისტენტებს არ აქვთ კონტექსტური მეხსიერება', 'level': 0},
        {'text': '❌ არაეფექტური ინფორმაციის ძებნა დიდ ბაზებში', 'level': 0},
        {'text': '❌ მაღალი ღირებულება ერთმოდელიანი არქიტექტურით', 'level': 0},
        {'text': '❌ არ არსებობს მუდმივი სესიის მდგომარეობა პლატფორმებზე', 'level': 0},
        {'text': ''},
        {'text': 'პროექტის მიზანი:', 'header': True},
        {'text': ''},
        {'text': '✅ თემატური ვექტორული მეხსიერება', 'success': True, 'level': 0},
        {'text': '✅ ღირებულების ოპტიმიზირებული არქიტექტურა', 'success': True, 'level': 0},
        {'text': '✅ მუდმივი სესიის მართვა', 'success': True, 'level': 0},
    ])

    # Slide 3: სისტემის არქიტექტურა
    slide = create_content_slide(prs, "სისტემის არქიტექტურა", "🏗️")
    add_bullet_list(slide, [
        {'text': 'მიკროსერვისული არქიტექტურა:', 'header': True},
        {'text': ''},
        {'text': '1️⃣ API Layer (Actix-Web)', 'level': 0, 'size': 18},
        {'text': 'REST API + აუთენტიფიკაცია', 'level': 1},
        {'text': 'მოთხოვნების მარშრუტიზაცია', 'level': 1},
        {'text': ''},
        {'text': '2️⃣ AI Engine (ReAct Loop)', 'level': 0, 'size': 18},
        {'text': 'გეგმა → ძებნა → შეფასება → მოქმედება', 'level': 1},
        {'text': 'მრავალი პროვაიდერი (Claude, GPT, Gemini)', 'level': 1},
        {'text': ''},
        {'text': '3️⃣ თემატური Router (ვექტორული)', 'level': 0, 'size': 18},
        {'text': 'სემანტიკური თემების აღმოჩენა', 'level': 1},
        {'text': 'მრავალკოლექციური ძებნა', 'level': 1},
        {'text': ''},
        {'text': '4️⃣ მეხსიერების Backend (Qdrant)', 'level': 0, 'size': 18},
        {'text': 'ვექტორული ბაზა სემანტიკური ძებნისთვის', 'level': 1},
    ])

    # Slide 4: Topic Router - ინოვაცია
    slide = create_content_slide(prs, "Topic Router - ძირითადი ინოვაცია", "💡")
    add_bullet_list(slide, [
        {'text': 'ორსაფეხურიანი ვექტორული ძებნა:', 'header': True},
        {'text': ''},
        {'text': 'ეტაპი 1: თემების აღმოჩენა', 'level': 0, 'size': 18},
        {'text': 'მოთხოვნა: "რა არის ჩემი Telegram ID?"', 'level': 1},
        {'text': '  ↓', 'level': 1},
        {'text': 'ძებნა topics_metadata-ში', 'level': 1},
        {'text': '  ↓', 'level': 1},
        {'text': 'ნაპოვნია: telegram (0.92), contacts (0.71)', 'level': 1, 'success': True},
        {'text': ''},
        {'text': 'ეტაპი 2: მიზნობრივი ძებნა', 'level': 0, 'size': 18},
        {'text': 'ძებნა topic_telegram კოლექციაში', 'level': 1},
        {'text': '  ↓', 'level': 1},
        {'text': 'შედეგი: "მომხმარებლის Telegram ID: 1698254221"', 'level': 1, 'success': True},
    ])

    # Add benefits
    benefits_box = slide.shapes.add_textbox(Inches(1), Inches(6), Inches(8), Inches(1))
    tf = benefits_box.text_frame
    tf.text = "✨ უპირატესობები: 10x სწრაფი ძებნა | მაღალი სიზუსტე | ორგანიზებული მონაცემები"
    tf.paragraphs[0].font.size = Pt(14)
    tf.paragraphs[0].font.color.rgb = COLORS['success']
    tf.paragraphs[0].alignment = PP_ALIGN.CENTER

    # Slide 5: ღირებულების ოპტიმიზაცია
    slide = create_content_slide(prs, "ღირებულების ოპტიმიზაცია", "💰")
    add_bullet_list(slide, [
        {'text': 'მულტი-მოდელური სტრატეგია:', 'header': True},
        {'text': ''},
        {'text': '🎯 ამოცანების განაწილება:', 'level': 0, 'size': 18},
        {'text': 'მთავარი აზროვნება → Claude Opus 4.8', 'level': 1},
        {'text': 'კლასიფიკაცია → Claude Haiku (60x იაფი!)', 'level': 1, 'success': True},
        {'text': 'შეჯამება → Claude Haiku', 'level': 1, 'success': True},
        {'text': ''},
        {'text': '⚡ ჭკვიანური კლასიფიკაცია (3-დონიანი):', 'level': 0, 'size': 18},
        {'text': '1. Keyword matching → ᲣᲤᲐᲡᲝ (90%)', 'level': 1, 'success': True},
        {'text': '2. Vector search → embedding (9%)', 'level': 1},
        {'text': '3. LLM classification → Haiku (1%)', 'level': 1},
    ])

    # Add cost stats
    add_stats_box(slide, [
        {'value': '$984', 'label': 'ადრე (თვეში)'},
        {'value': '$114', 'label': 'ახლა (თვეში)'},
        {'value': '88%', 'label': 'დაზოგვა'}
    ])

    # Slide 6: სესიის მენეჯმენტი
    slide = create_content_slide(prs, "სესიის მენეჯმენტი", "🔄")
    add_bullet_list(slide, [
        {'text': 'მუდმივი საუბრის მდგომარეობა:', 'header': True},
        {'text': ''},
        {'text': '✓ პლატფორმებზე გადაჭიმული სესიები', 'success': True},
        {'text': '✓ შეტყობინებების ისტორია ჭკვიანი შემოკლებით', 'success': True},
        {'text': '✓ ავტომატური სესიის ვადა (TTL)', 'success': True},
        {'text': '✓ დასრულებული ამოცანების თვალყურის დევნება', 'success': True},
        {'text': ''},
        {'text': 'Loop პრევენცია:', 'header': True},
        {'text': ''},
        {'text': '🛡️ განმეორებადი ბრძანებების გამოვლენა', 'level': 0},
        {'text': '🛡️ უსასრულო ციკლების თავიდან აცილება', 'level': 0},
        {'text': '🛡️ სესიებზე გადაჭიმული დასრულებული ამოცანები', 'level': 0},
        {'text': ''},
        {'text': '💾 მონაცემთა ბაზა:', 'header': True},
        {'text': 'RAM: HashMap + SQLite: naoko_sessions.db', 'level': 1},
    ])

    # Slide 7: ტექნოლოგიური სტეკი
    slide = create_content_slide(prs, "ტექნოლოგიური სტეკი", "🛠️")
    add_bullet_list(slide, [
        {'text': 'Backend:', 'header': True},
        {'text': 'Rust (უსაფრთხო, სწრაფი, კონკურენტული)', 'level': 1},
        {'text': 'Actix-Web (async HTTP სერვერი)', 'level': 1},
        {'text': 'Tokio (async runtime)', 'level': 1},
        {'text': ''},
        {'text': 'AI/ML:', 'header': True},
        {'text': 'Claude API (Anthropic)', 'level': 1},
        {'text': 'Qdrant (ვექტორული ბაზა)', 'level': 1},
        {'text': 'Ollama (ლოკალური embeddings)', 'level': 1},
        {'text': ''},
        {'text': 'ინტეგრაციები:', 'header': True},
        {'text': 'Telegram, Email, Voice (TTS), Notifications', 'level': 1},
        {'text': ''},
        {'text': '📊 მონაცემთა შენახვა:', 'header': True},
        {'text': 'Qdrant: ვექტორული მეხსიერება', 'level': 1},
        {'text': 'SQLite: სესიების ლოგები', 'level': 1},
    ])

    # Slide 8: ძირითადი ფუნქციები
    slide = create_content_slide(prs, "ძირითადი ფუნქციები", "✨")
    add_bullet_list(slide, [
        {'text': '1. მულტი-პლატფორმული მხარდაჭერა', 'header': True},
        {'text': '6+ პლატფორმა: Telegram, Discord, CLI, Voice, Email, SMS', 'level': 1, 'success': True},
        {'text': 'ავტომატური პასუხის მარშრუტიზაცია', 'level': 1},
        {'text': ''},
        {'text': '2. ინტელექტუალური მეხსიერება', 'header': True},
        {'text': 'სემანტიკური + keyword ძებნა', 'level': 1},
        {'text': 'Entity extraction (ემაილები, ტელეფონები, თარიღები)', 'level': 1},
        {'text': '95% სიმსგავსის დედუპლიკაცია', 'level': 1},
        {'text': ''},
        {'text': '3. ამოცანების ავტომატიზაცია', 'header': True},
        {'text': 'Cron-ის მსგავსი დაგეგმვა', 'level': 1},
        {'text': 'ინსტრუმენტების აღსრულება', 'level': 1},
        {'text': 'მრავალსაფეხურიანი დაგეგმვა', 'level': 1},
    ])

    # Slide 9: მუშაობის მაჩვენებლები
    slide = create_content_slide(prs, "მუშაობის მაჩვენებლები", "📈")
    add_bullet_list(slide, [
        {'text': 'ძებნის სიჩქარე:', 'header': True},
        {'text': 'Topic Router: ~200ms საშუალოდ', 'level': 1, 'success': True},
        {'text': 'Vector search: ~150ms კოლექციაზე', 'level': 1, 'success': True},
        {'text': 'Keyword კლასიფიკაცია: <1ms (ᲣᲤᲐᲡᲝ!)', 'level': 1, 'success': True},
        {'text': ''},
        {'text': 'ეფექტურობა:', 'header': True},
        {'text': 'დედუპლიკაციის კოეფიციენტი: 92%', 'level': 1},
        {'text': 'Token შემცირება: 60%', 'level': 1},
        {'text': 'კლასიფიკაცია: 90% უფასო', 'level': 1},
        {'text': ''},
        {'text': 'საიმედოობა:', 'header': True},
        {'text': 'Loop პრევენცია: 100%', 'level': 1, 'success': True},
        {'text': 'Auto-retry: 5 მცდელობა', 'level': 1},
    ])

    add_stats_box(slide, [
        {'value': '10x', 'label': 'სწრაფი ძებნა'},
        {'value': '92%', 'label': 'დედუპლიკაცია'},
        {'value': '100%', 'label': 'Loop თავიდან'}
    ])

    # Slide 10: გამოყენების შემთხვევები
    slide = create_content_slide(prs, "გამოყენების შემთხვევები", "💼")
    add_bullet_list(slide, [
        {'text': 'პერსონალური ასისტენტი:', 'header': True},
        {'text': '"რა ჰქვია ჩემს კატას?" → personal თემაში ძებნა', 'level': 1},
        {'text': '"გაუგზავნე ემაილი უფროსს" → work თემაში ძებნა', 'level': 1},
        {'text': '"რა არის ჩემი Telegram ID?" → telegram თემაში ძებნა', 'level': 1},
        {'text': ''},
        {'text': 'ამოცანების ავტომატიზაცია:', 'header': True},
        {'text': 'განმეორებადი ემაილების დაგეგმვა', 'level': 1},
        {'text': 'Cron jobs-ების შექმნა', 'level': 1},
        {'text': 'მრავალსაფეხურიანი სამუშაოები', 'level': 1},
        {'text': ''},
        {'text': 'პლატფორმების ინტეგრაცია:', 'header': True},
        {'text': 'Telegram-ით კითხვა → Desktop შეტყობინება', 'level': 1, 'success': True},
        {'text': 'ხმოვანი ბრძანება → Email პასუხი', 'level': 1, 'success': True},
    ])

    # Slide 11: შედეგები და მიღწევები
    slide = create_content_slide(prs, "შედეგები და მიღწევები", "🏆")
    add_bullet_list(slide, [
        {'text': 'ინოვაცია:', 'header': True},
        {'text': '✨ თემაზე დაფუძნებული ვექტორული routing სისტემა', 'level': 0, 'success': True},
        {'text': '✨ 3-დონიანი კლასიფიკაცია (keyword → vector → LLM)', 'level': 0, 'success': True},
        {'text': '✨ მულტი-მოდელური ოპტიმიზაცია', 'level': 0, 'success': True},
        {'text': ''},
        {'text': 'მუშაობა:', 'header': True},
        {'text': '88% ღირებულების შემცირება ($870/თვე)', 'level': 0, 'success': True},
        {'text': '10x სწრაფი ძებნა topic routing-ით', 'level': 0, 'success': True},
        {'text': '90% კლასიფიკაცია LLM გარეშე', 'level': 0, 'success': True},
        {'text': ''},
        {'text': 'ფუნქციონალი:', 'header': True},
        {'text': '✓ 6+ პლატფორმის ინტეგრაცია', 'level': 0},
        {'text': '✓ Loop პრევენცია და task tracking', 'level': 0},
        {'text': '✓ Hybrid semantic + keyword search', 'level': 0},
    ])

    # Slide 12: გამოწვევები და გადაწყვეტილებები
    slide = create_content_slide(prs, "გამოწვევები და გადაწყვეტილებები", "⚡")
    add_bullet_list(slide, [
        {'text': '⚠️ გამოწვევა 1: მაღალი API ღირებულება', 'warning': True},
        {'text': 'გადაწყვეტა: Multi-model + keyword კლასიფიკაცია', 'level': 1},
        {'text': 'შედეგი: 88% ღირებულების შემცირება', 'level': 1, 'success': True},
        {'text': ''},
        {'text': '⚠️ გამოწვევა 2: ნელი ძებნა დიდ ბაზებში', 'warning': True},
        {'text': 'გადაწყვეტა: თემატური კოლექციების routing', 'level': 1},
        {'text': 'შედეგი: 10x სწრაფი ძებნა', 'level': 1, 'success': True},
        {'text': ''},
        {'text': '⚠️ გამოწვევა 3: უსასრულო ციკლები', 'warning': True},
        {'text': 'გადაწყვეტა: Command tracking + session persistence', 'level': 1},
        {'text': 'შედეგი: 100% loop პრევენცია', 'level': 1, 'success': True},
        {'text': ''},
        {'text': '⚠️ გამოწვევა 4: Context window ლიმიტები', 'warning': True},
        {'text': 'გადაწყვეტა: ჭკვიანი trimming + summarization', 'level': 1},
        {'text': 'შედეგი: 40% token შემცირება', 'level': 1, 'success': True},
    ])

    # Slide 13: მომავალი განვითარება
    slide = create_content_slide(prs, "მომავალი განვითარება", "🚀")
    add_bullet_list(slide, [
        {'text': 'მოკლევადიანი (1-3 თვე):', 'header': True},
        {'text': 'Prompt caching (75% დამატებითი დაზოგვა)', 'level': 1},
        {'text': 'Batch processing', 'level': 1},
        {'text': 'WhatsApp, Slack ინტეგრაციები', 'level': 1},
        {'text': ''},
        {'text': 'საშუალოვადიანი (3-6 თვე):', 'header': True},
        {'text': 'Fine-tuned კლასიფიკაციის მოდელი (100% უფასო)', 'level': 1, 'success': True},
        {'text': 'Graph-based მეხსიერება', 'level': 1},
        {'text': 'Voice cloning პერსონალიზებული პასუხებისთვის', 'level': 1},
        {'text': ''},
        {'text': 'გრძელვადიანი (6-12 თვე):', 'header': True},
        {'text': 'მრავალმომხმარებლიანი მხარდაჭერა', 'level': 1},
        {'text': 'მობილური აპლიკაცია (iOS/Android)', 'level': 1},
        {'text': 'API marketplace custom tools-ებისთვის', 'level': 1},
    ])

    # Slide 14: დასკვნა
    slide = create_content_slide(prs, "დასკვნა", "📝")
    add_bullet_list(slide, [
        {'text': 'პროექტის მთავარი მიღწევები:', 'header': True},
        {'text': ''},
        {'text': '✓ ინოვაციური თემატური მეხსიერების არქიტექტურა', 'success': True, 'size': 17},
        {'text': '✓ ღირებულების ოპტიმიზაცია (88% დაზოგვა)', 'success': True, 'size': 17},
        {'text': '✓ ინტელექტუალური სესიების მართვა', 'success': True, 'size': 17},
        {'text': '✓ 6+ პლატფორმის ინტეგრაცია', 'success': True, 'size': 17},
        {'text': ''},
        {'text': 'ძირითადი ინოვაციები:', 'header': True},
        {'text': '1️⃣ ვექტორული თემატური routing', 'level': 0, 'size': 16},
        {'text': '2️⃣ 3-დონიანი კლასიფიკაცია', 'level': 0, 'size': 16},
        {'text': '3️⃣ მუდმივი task tracking', 'level': 0, 'size': 16},
        {'text': ''},
        {'text': '💫 ეს პროექტი აჩვენებს თანამედროვე AI', 'level': 0, 'size': 16},
        {'text': 'სისტემების დიზაინს, რომელიც აერთიანებს', 'level': 0, 'size': 16},
        {'text': 'ეფექტურობას, ინტელექტს და პრაქტიკულობას.', 'level': 0, 'size': 16},
    ])

    # Slide 15: კითხვები
    slide = create_content_slide(prs, "კითხვები?", "💬")

    # Thank you box
    thanks_box = slide.shapes.add_shape(
        MSO_SHAPE.ROUNDED_RECTANGLE,
        Inches(2.5), Inches(2.5),
        Inches(5), Inches(2.5)
    )
    thanks_box.fill.gradient()
    thanks_box.fill.gradient_angle = 45
    thanks_box.fill.gradient_stops[0].color.rgb = COLORS['primary']
    thanks_box.fill.gradient_stops[1].color.rgb = COLORS['secondary']
    thanks_box.line.fill.background()

    text_frame = thanks_box.text_frame
    text_frame.text = "გმადლობთ ყურადღებისთვის!\n\n📧 sosotae1615@gmail.com\n💻 NAOKO-CORE\n🚀 Rust + AI + Vector DB"

    for paragraph in text_frame.paragraphs:
        paragraph.alignment = PP_ALIGN.CENTER
        paragraph.font.size = Pt(18)
        paragraph.font.color.rgb = COLORS['white']
        paragraph.space_after = Pt(8)

    # Save
    prs.save('NAOKO_CORE_თანამედროვე_პრეზენტაცია.pptx')
    print("✅ თანამედროვე პრეზენტაცია შექმნილია!")
    print("   📊 NAOKO_CORE_თანამედროვე_პრეზენტაცია.pptx")

if __name__ == '__main__':
    try:
        create_presentation()
    except ImportError:
        print("❌ Error: python-pptx ბიბლიოთეკა არ არის დაინსტალირებული")
        print("დააინსტალირე ბრძანებით: pip install python-pptx")
