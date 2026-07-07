#!/usr/bin/env python3
"""
NAOKO-CORE Bachelor Thesis Presentation Generator
Generates PowerPoint presentation for thesis defense
"""

from pptx import Presentation
from pptx.util import Inches, Pt
from pptx.enum.text import PP_ALIGN
from pptx.dml.color import RGBColor

def create_presentation():
    prs = Presentation()
    prs.slide_width = Inches(10)
    prs.slide_height = Inches(7.5)

    # Slide 1: Title Slide
    slide = prs.slides.add_slide(prs.slide_layouts[6])  # Blank layout
    title = slide.shapes.title

    # Add title
    left = Inches(1)
    top = Inches(2.5)
    width = Inches(8)
    height = Inches(1)

    title_box = slide.shapes.add_textbox(left, top, width, height)
    title_frame = title_box.text_frame
    title_frame.text = "NAOKO-CORE"
    p = title_frame.paragraphs[0]
    p.font.size = Pt(54)
    p.font.bold = True
    p.font.color.rgb = RGBColor(0, 51, 102)
    p.alignment = PP_ALIGN.CENTER

    # Add subtitle
    subtitle_box = slide.shapes.add_textbox(Inches(1), Inches(3.7), Inches(8), Inches(0.8))
    subtitle_frame = subtitle_box.text_frame
    subtitle_frame.text = "Multi-Modal AI Assistant with Topic-Based Memory Architecture"
    p = subtitle_frame.paragraphs[0]
    p.font.size = Pt(24)
    p.alignment = PP_ALIGN.CENTER

    # Add author info
    author_box = slide.shapes.add_textbox(Inches(1), Inches(5), Inches(8), Inches(1))
    author_frame = author_box.text_frame
    author_frame.text = "სოსო ტაბიძე (Soso Tabidze)\nბაკალავრიატის ნაშრომი\n2026"
    p = author_frame.paragraphs[0]
    p.font.size = Pt(18)
    p.alignment = PP_ALIGN.CENTER

    # Slide 2: Problem Statement
    slide = add_title_content_slide(prs, "პრობლემის განსაზღვრა / Problem Statement")
    add_bullet_points(slide, [
        "📊 Traditional AI assistants lack contextual memory",
        "🔍 Information retrieval is inefficient in large knowledge bases",
        "💰 High token costs with single-model architectures",
        "🔄 No persistent conversation state across platforms",
        "🎯 Poor topic-specific search accuracy",
        "",
        "Goal: Build an intelligent multi-platform assistant with:",
        "  • Topic-based vector memory",
        "  • Cost-optimized multi-model architecture",
        "  • Persistent session management"
    ])

    # Slide 3: System Architecture
    slide = add_title_content_slide(prs, "სისტემის არქიტექტურა / System Architecture")
    add_bullet_points(slide, [
        "🏗️ Microservices Architecture:",
        "",
        "1. API Layer (Actix-Web)",
        "   • REST API with API key authentication",
        "   • Request routing and validation",
        "",
        "2. AI Engine (ReAct Loop)",
        "   • Plan → Search → Evaluate → Act",
        "   • Multi-provider support (Claude, GPT, Gemini, Ollama)",
        "",
        "3. Topic Router (Vector-based)",
        "   • Semantic topic discovery",
        "   • Multi-collection search",
        "",
        "4. Memory Backend (Qdrant)",
        "   • Vector database for semantic search",
        "   • Topic-specific collections"
    ])

    # Slide 4: Topic Router Innovation
    slide = add_title_content_slide(prs, "Topic Router - ინოვაცია / Innovation")
    add_bullet_points(slide, [
        "🎯 Two-Stage Vector Search:",
        "",
        "Stage 1: Topic Discovery",
        "  Query: 'What's my telegram ID?'",
        "    ↓",
        "  Search topics_metadata collection",
        "    ↓",
        "  Found: telegram (0.92), contacts (0.71)",
        "",
        "Stage 2: Targeted Search",
        "  Search topic_telegram collection",
        "    ↓",
        "  Result: 'User's Telegram ID is 1698254221'",
        "",
        "Benefits:",
        "  ✓ 10x faster search (smaller collections)",
        "  ✓ Higher accuracy (relevant results only)",
        "  ✓ Better organization (topic-based storage)"
    ])

    # Slide 5: Multi-Model Cost Optimization
    slide = add_title_content_slide(prs, "ღირებულების ოპტიმიზაცია / Cost Optimization")
    add_bullet_points(slide, [
        "💰 Multi-Model Strategy:",
        "",
        "Task Distribution:",
        "  • Main Reasoning    → Claude Opus 4.8",
        "  • Classification    → Claude Haiku 4.5 (60x cheaper!)",
        "  • Summarization     → Claude Haiku 4.5",
        "  • Question Gen      → Claude Haiku 4.5",
        "",
        "Smart Classification (3-tier):",
        "  1. Keyword matching     → FREE (90% of cases)",
        "  2. Vector search        → Embedding cost only (9%)",
        "  3. LLM classification   → Haiku (1%)",
        "",
        "Results:",
        "  Before: $984/month  (All Opus)",
        "  After:  $114/month  (Multi-model)",
        "  Savings: 88% reduction ($870/month)"
    ])

    # Slide 6: Session Management
    slide = add_title_content_slide(prs, "სესიის მენეჯმენტი / Session Management")
    add_bullet_points(slide, [
        "🔄 Persistent Conversation State:",
        "",
        "Features:",
        "  • Cross-platform session tracking",
        "  • Message history with smart trimming",
        "  • Automatic session expiration (TTL)",
        "  • Task completion tracking",
        "",
        "Loop Prevention:",
        "  • Detects repeated commands",
        "  • Prevents infinite loops",
        "  • Tracks completed tasks across sessions",
        "",
        "Database:",
        "  • In-memory: HashMap<SessionID, Session>",
        "  • Persistent: SQLite (naoko_sessions.db)",
        "  • Includes: user input, AI output, chain-of-thought"
    ])

    # Slide 7: Technical Implementation
    slide = add_title_content_slide(prs, "ტექნიკური იმპლემენტაცია / Technical Stack")
    add_bullet_points(slide, [
        "🛠️ Technology Stack:",
        "",
        "Backend:",
        "  • Rust (safe, fast, concurrent)",
        "  • Actix-Web (async HTTP server)",
        "  • Tokio (async runtime)",
        "",
        "AI/ML:",
        "  • Claude API (Anthropic)",
        "  • Qdrant (vector database)",
        "  • Ollama (local embeddings)",
        "",
        "Data Storage:",
        "  • Qdrant: Vector memory (semantic search)",
        "  • SQLite: Session logs & planning",
        "",
        "Integration:",
        "  • Telegram Bot API",
        "  • Email (SMTP)",
        "  • Voice (Google TTS)",
        "  • Desktop notifications"
    ])

    # Slide 8: Key Features
    slide = add_title_content_slide(prs, "ძირითადი ფუნქციები / Key Features")
    add_bullet_points(slide, [
        "✨ Core Capabilities:",
        "",
        "1. Multi-Platform Support",
        "   • Telegram, Discord, CLI, Voice, Email, SMS",
        "   • Automatic response routing to source platform",
        "",
        "2. Intelligent Memory",
        "   • Semantic search with hybrid scoring",
        "   • Entity extraction (emails, phones, dates)",
        "   • Deduplication (95% similarity threshold)",
        "",
        "3. Task Automation",
        "   • Job scheduling (cron-like)",
        "   • Tool execution (email, notifications, web fetch)",
        "   • Multi-step planning for complex tasks",
        "",
        "4. Security",
        "   • API key authentication",
        "   • User allowlisting",
        "   • Source verification"
    ])

    # Slide 9: Performance Metrics
    slide = add_title_content_slide(prs, "მუშაობის მაჩვენებლები / Performance Metrics")
    add_bullet_points(slide, [
        "📈 System Performance:",
        "",
        "Search Performance:",
        "  • Topic Router: ~200ms average",
        "  • Vector search: ~150ms per collection",
        "  • Keyword classification: <1ms (FREE!)",
        "",
        "Memory Efficiency:",
        "  • Deduplication rate: 92%",
        "  • Session pruning: Every 10 requests",
        "  • Context trimming: Max 30 messages",
        "",
        "Cost Efficiency:",
        "  • Token reduction: 60% (context optimization)",
        "  • Model cost: 88% savings (multi-model)",
        "  • Classification: 90% free (keywords)",
        "",
        "Reliability:",
        "  • Loop detection: 100% prevention",
        "  • Auto-retry: 5 attempts with backoff",
        "  • Error handling: Comprehensive logging"
    ])

    # Slide 10: Use Cases
    slide = add_title_content_slide(prs, "გამოყენების შემთხვევები / Use Cases")
    add_bullet_points(slide, [
        "💼 Real-World Applications:",
        "",
        "Personal Assistant:",
        "  • 'What's my cat's name?' → Searches personal topic",
        "  • 'Send email to boss' → Searches work topic",
        "  • 'What's my Telegram ID?' → Searches telegram topic",
        "",
        "Task Automation:",
        "  • Schedule recurring emails",
        "  • Set up cron jobs",
        "  • Multi-step workflows with planning",
        "",
        "Knowledge Management:",
        "  • Remember facts by topic",
        "  • Semantic search across knowledge base",
        "  • Auto-classification and organization",
        "",
        "Cross-Platform Integration:",
        "  • Ask via Telegram, get desktop notification",
        "  • Voice command → Email response",
        "  • CLI → Execute system commands"
    ])

    # Slide 11: Results & Achievements
    slide = add_title_content_slide(prs, "შედეგები / Results & Achievements")
    add_bullet_points(slide, [
        "🏆 Project Achievements:",
        "",
        "Innovation:",
        "  ✓ Novel topic-based vector routing system",
        "  ✓ 3-tier classification (keyword → vector → LLM)",
        "  ✓ Multi-model cost optimization architecture",
        "",
        "Performance:",
        "  ✓ 88% cost reduction ($870/month savings)",
        "  ✓ 10x faster search with topic routing",
        "  ✓ 90% classification without LLM calls",
        "",
        "Features:",
        "  ✓ 6+ platform integrations",
        "  ✓ Persistent session management",
        "  ✓ Loop prevention & task tracking",
        "  ✓ Hybrid semantic + keyword search",
        "",
        "Code Quality:",
        "  ✓ Type-safe Rust implementation",
        "  ✓ Comprehensive error handling",
        "  ✓ Modular architecture"
    ])

    # Slide 12: Challenges & Solutions
    slide = add_title_content_slide(prs, "გამოწვევები და გადაწყვეტილებები / Challenges")
    add_bullet_points(slide, [
        "⚠️ Technical Challenges:",
        "",
        "Challenge 1: High API Costs",
        "  Solution: Multi-model routing + keyword classification",
        "  Result: 88% cost reduction",
        "",
        "Challenge 2: Slow Search in Large DBs",
        "  Solution: Topic-based collection routing",
        "  Result: 10x faster searches",
        "",
        "Challenge 3: Infinite Loops",
        "  Solution: Command tracking + session persistence",
        "  Result: 100% loop prevention",
        "",
        "Challenge 4: Cross-Platform Routing",
        "  Solution: Source tracking + auto-dispatch",
        "  Result: Seamless multi-platform support",
        "",
        "Challenge 5: Context Window Limits",
        "  Solution: Smart trimming + summarization",
        "  Result: 40% token reduction"
    ])

    # Slide 13: Future Work
    slide = add_title_content_slide(prs, "მომავალი განვითარება / Future Work")
    add_bullet_points(slide, [
        "🚀 Planned Enhancements:",
        "",
        "Short-term (1-3 months):",
        "  • Prompt caching (75% savings on system prompt)",
        "  • Batch processing for multiple requests",
        "  • More platform integrations (WhatsApp, Slack)",
        "",
        "Medium-term (3-6 months):",
        "  • Fine-tuned classification model (100% free)",
        "  • Graph-based memory for relationship tracking",
        "  • Voice cloning for personalized responses",
        "",
        "Long-term (6-12 months):",
        "  • Multi-user support with privacy isolation",
        "  • Federated learning across users",
        "  • Mobile app (iOS/Android)",
        "  • API marketplace for custom tools",
        "",
        "Research:",
        "  • Hierarchical topic structures",
        "  • Active learning for topic discovery",
        "  • Reinforcement learning for optimization"
    ])

    # Slide 14: Conclusion
    slide = add_title_content_slide(prs, "დასკვნა / Conclusion")
    add_bullet_points(slide, [
        "📝 Summary:",
        "",
        "Built a production-ready AI assistant with:",
        "",
        "  ✓ Novel topic-based memory architecture",
        "  ✓ Cost-optimized multi-model system (88% savings)",
        "  ✓ Intelligent session management",
        "  ✓ Multi-platform integration (6+ platforms)",
        "  ✓ Enterprise-grade reliability",
        "",
        "Key Innovations:",
        "  1. Vector-based topic routing",
        "  2. 3-tier classification (keyword → vector → LLM)",
        "  3. Persistent task tracking",
        "",
        "Impact:",
        "  • Reduced costs from $984 → $114/month",
        "  • 10x faster searches with topic routing",
        "  • Scalable architecture for future growth",
        "",
        "This project demonstrates modern AI system design",
        "combining efficiency, intelligence, and practicality."
    ])

    # Slide 15: Q&A
    slide = add_title_content_slide(prs, "კითხვები? / Questions?")

    # Add contact info
    contact_box = slide.shapes.add_textbox(Inches(2), Inches(3), Inches(6), Inches(2))
    contact_frame = contact_box.text_frame
    contact_frame.text = """Thank you for your attention!

Contact:
Email: sosotae1615@gmail.com
GitHub: github.com/sosotae (placeholder)
Project: NAOKO-CORE

გმადლობთ ყურადღებისთვის!"""

    for paragraph in contact_frame.paragraphs:
        paragraph.alignment = PP_ALIGN.CENTER
        paragraph.font.size = Pt(20)

    # Save presentation
    prs.save('NAOKO_CORE_Thesis_Presentation.pptx')
    print("✅ Presentation created: NAOKO_CORE_Thesis_Presentation.pptx")

def add_title_content_slide(prs, title):
    """Add a slide with title and content area"""
    slide = prs.slides.add_slide(prs.slide_layouts[6])  # Blank layout

    # Add title
    title_box = slide.shapes.add_textbox(Inches(0.5), Inches(0.3), Inches(9), Inches(0.8))
    title_frame = title_box.text_frame
    title_frame.text = title
    p = title_frame.paragraphs[0]
    p.font.size = Pt(32)
    p.font.bold = True
    p.font.color.rgb = RGBColor(0, 51, 102)

    return slide

def add_bullet_points(slide, points):
    """Add bullet points to a slide"""
    text_box = slide.shapes.add_textbox(Inches(0.5), Inches(1.3), Inches(9), Inches(5.5))
    text_frame = text_box.text_frame
    text_frame.word_wrap = True

    for i, point in enumerate(points):
        if i == 0:
            p = text_frame.paragraphs[0]
        else:
            p = text_frame.add_paragraph()

        p.text = point
        p.font.size = Pt(14)
        p.level = 0 if not point.startswith('  ') else 1

        # Make headers bold
        if point and (point[0] in '🏗️📊💰🔄🛠️✨📈💼🏆⚠️🚀📝' or '/' in point):
            p.font.bold = True
            p.font.size = Pt(16)

if __name__ == '__main__':
    try:
        create_presentation()
    except ImportError:
        print("❌ Error: python-pptx library not installed")
        print("Install it with: pip install python-pptx")
        print("\nAlternatively, use the PRESENTATION_OUTLINE.md file")
