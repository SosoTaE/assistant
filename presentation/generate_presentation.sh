#!/bin/bash
# Generate NAOKO-CORE Thesis Presentation

echo "🎓 Generating Bachelor Thesis Presentation..."
echo ""

# Check if python-pptx is installed
if python3 -c "import pptx" 2>/dev/null; then
    echo "✅ python-pptx is installed"
    echo "📄 Generating PowerPoint presentation..."
    python3 create_presentation.py

    if [ $? -eq 0 ]; then
        echo ""
        echo "✅ Success! Presentation created:"
        echo "   📊 NAOKO_CORE_Thesis_Presentation.pptx"
        echo ""
        echo "You can now:"
        echo "  1. Open it in LibreOffice Impress or Microsoft PowerPoint"
        echo "  2. Customize the design/colors"
        echo "  3. Add diagrams or images"
        echo ""
    else
        echo "❌ Error generating presentation"
        exit 1
    fi
else
    echo "⚠️  python-pptx is not installed"
    echo ""
    echo "Installing python-pptx..."
    pip install python-pptx --user

    if [ $? -eq 0 ]; then
        echo "✅ Installation successful"
        echo "📄 Generating presentation..."
        python3 create_presentation.py
    else
        echo ""
        echo "❌ Installation failed. Please install manually:"
        echo "   pip install python-pptx"
        echo ""
        echo "Alternatively, use the PRESENTATION_OUTLINE.md file"
        echo "and create the presentation manually."
    fi
fi

echo ""
echo "📋 Additional resources created:"
echo "   • PRESENTATION_OUTLINE.md (detailed outline)"
echo "   • COST_OPTIMIZATION.md (cost analysis)"
echo ""
echo "Good luck with your thesis defense! 🎓"
echo "წარმატებები დიპლომის დაცვაზე! 🇬🇪"
