#include "theme.h"

#include <QFontDatabase>
#include <QFontInfo>
#include <QPalette>

#include <algorithm>
#include <cmath>

namespace theme {

namespace {

constexpr float BorderStrength = 0.25F;
constexpr float QuoteTextStrength = 0.75F;
constexpr float HoverStrength = 0.08F;
constexpr float SelectionStrength = 0.3F;
constexpr float MatchStrength = 0.4F;

// Giros de tono desde el acento. Con el violeta de Amatista dan violeta, rosa,
// cian, verde, ámbar y azul
constexpr std::array<int, 6> HeadingHueShifts{0, 56, -64, -129, 134, -40};
constexpr int StrongHueShift = 110;
constexpr int EmphasisHueShift = -64;
constexpr int CodeHueShift = 134;
// Partes de los bloques de código
constexpr int KeywordHueShift = 56;
constexpr int NameHueShift = -64;
constexpr int StringHueShift = -129;
constexpr int ConstantHueShift = 134;

// Mínimo de WCAG AA para texto normal
constexpr double MinContrast = 4.5;
constexpr float LightnessStep = 0.02F;

// Color entre el fondo y el texto: se distingue en temas claros y oscuros
QColor blend(const QColor &background, const QColor &text, float amount)
{
    const auto mix = [amount](float from, float to) { return from + (to - from) * amount; };
    return QColor::fromRgbF(mix(background.redF(), text.redF()),
                            mix(background.greenF(), text.greenF()),
                            mix(background.blueF(), text.blueF()));
}

double luminance(const QColor &color)
{
    const auto linear = [](double channel) {
        return channel <= 0.04045 ? channel / 12.92 : std::pow((channel + 0.055) / 1.055, 2.4);
    };
    return 0.2126 * linear(color.redF()) + 0.7152 * linear(color.greenF())
           + 0.0722 * linear(color.blueF());
}

double contrast(const QColor &a, const QColor &b)
{
    const auto [dark, light] = std::minmax({luminance(a), luminance(b)});
    return (light + 0.05) / (dark + 0.05);
}

// Acento con el tono girado y la claridad necesaria para leerse sobre el fondo
QColor accent(const QPalette &palette, int hueShift)
{
    // El código y las cabeceras de tabla van sobre Window; el resto, sobre Base
    const QColor base = palette.color(QPalette::Base);
    const QColor window = palette.color(QPalette::Window);
    const QColor color = palette.color(QPalette::Highlight).toHsl();
    const float hue = static_cast<float>((color.hslHue() + hueShift + 360) % 360) / 360.0F;
    const float step = luminance(base) < 0.18 ? LightnessStep : -LightnessStep;

    float lightness = color.lightnessF();
    QColor result = QColor::fromHslF(hue, color.hslSaturationF(), lightness);
    while (std::min(contrast(result, base), contrast(result, window)) < MinContrast
           && lightness > 0.0F && lightness < 1.0F) {
        lightness = std::clamp(lightness + step, 0.0F, 1.0F);
        result = QColor::fromHslF(hue, color.hslSaturationF(), lightness);
    }
    return result.toRgb();
}

// Sin una fuente fija en la configuración, Qt puede devolver la normal
QString fixedFontFamily()
{
    const QFont font = QFontDatabase::systemFont(QFontDatabase::FixedFont);
    return QFontInfo(font).fixedPitch() ? font.family() : QStringLiteral("monospace");
}

} // namespace

std::array<QColor, 6> headingColors(const QPalette &palette)
{
    std::array<QColor, 6> colors;
    std::ranges::transform(HeadingHueShifts, colors.begin(),
                           [&palette](int shift) { return accent(palette, shift); });
    return colors;
}

QColor codeBackground(const QPalette &palette)
{
    return palette.color(QPalette::Window);
}

QColor matchBackground(const QPalette &palette)
{
    return blend(palette.color(QPalette::Base), palette.color(QPalette::Highlight), MatchStrength);
}

QString windowStyleSheet(const QPalette &palette)
{
    const QColor window = palette.color(QPalette::Window);
    const QColor text = palette.color(QPalette::Text);

    return QStringLiteral(
               "#card { background: %1; border-radius: 14px; }"
               "#notice { background: %4; color: %2; border-radius: 8px; padding: 6px 10px; }"
               "#searchBar QLineEdit { background: %3; color: %2; border: none; border-radius: 8px; padding: 6px 10px; }"
               "QTreeView { background: transparent; border: none; outline: none; padding: 8px 0 8px 8px; }"
               "QTreeView::item { padding: 5px 6px; border-radius: 8px; color: %2; }"
               "QTreeView::item:hover { background: %3; }"
               "QTreeView::item:selected { background: %4; }"
               "QTabBar::tab { padding: 6px 8px; margin-right: 4px; border-radius: 10px;"
               "  min-width: 60px; max-width: 220px; color: %5; background: transparent; }"
               "QTabBar::tab:hover { background: %3; }"
               "QTabBar::tab:selected { background: %1; color: %2; }"
               "QToolButton { border: none; border-radius: 8px; padding: 5px; background: transparent; }"
               "QTabBar QToolButton { padding: 1px; margin-right: 6px; border-radius: 6px; }"
               "QToolButton:hover { background: %4; }"
               "QSplitter::handle { background: transparent; }"
               "QScrollBar { background: transparent; border: none; }"
               "QScrollBar:vertical { width: 10px; }"
               "QScrollBar:horizontal { height: 10px; }"
               "QScrollBar::handle { background: %6; border-radius: 3px; margin: 2px; }"
               "QScrollBar::handle:vertical { min-height: 32px; }"
               "QScrollBar::handle:horizontal { min-width: 32px; }"
               "QScrollBar::handle:hover { background: %7; }"
               "QScrollBar::add-line, QScrollBar::sub-line { width: 0; height: 0; }"
               "QScrollBar::add-page, QScrollBar::sub-page { background: transparent; }")
        .arg(palette.color(QPalette::Base).name(),
             text.name(),
             blend(window, text, HoverStrength).name(),
             blend(window, palette.color(QPalette::Highlight), SelectionStrength).name(),
             blend(window, text, QuoteTextStrength).name(),
             blend(window, text, BorderStrength).name(),
             palette.color(QPalette::Highlight).name());
}

QString documentStyleSheet(const QPalette &palette)
{
    const QColor base = palette.color(QPalette::Base);
    const QColor text = palette.color(QPalette::Text);

    QString style = QStringLiteral(
                        "h1, h2, h3, h4, h5, h6 { margin-top: 20px; margin-bottom: 8px; }"
                        "p, table { margin-top: 8px; margin-bottom: 8px; }"
                        "pre { margin: 0; white-space: pre-wrap; }"
                        "code, pre { font-family: '%1'; }"
                        "code { background-color: %2; }"
                        "pre code { background-color: transparent; }"
                        "td.code { padding: 12px; }"
                        "td.quote { border-left: 4px solid %3; padding-left: 12px; color: %4; }"
                        "table.grid { border-collapse: collapse; }"
                        "th.grid, td.grid { border: 1px solid %5; padding: 6px; }"
                        "hr { background-color: %5; }"
                        "img { max-width: 100%; }"
                        "a { color: %6; }")
                        .arg(fixedFontFamily(),
                             palette.color(QPalette::Window).name(),
                             palette.color(QPalette::Highlight).name(),
                             blend(base, text, QuoteTextStrength).name(),
                             blend(base, text, BorderStrength).name(),
                             palette.color(QPalette::Link).name());

    style += QStringLiteral("strong { color: %1; } em { color: %2; } code { color: %3; }"
                            "th.grid { background-color: %4; color: %5; }")
                 .arg(accent(palette, StrongHueShift).name(),
                      accent(palette, EmphasisHueShift).name(),
                      accent(palette, CodeHueShift).name(),
                      palette.color(QPalette::Window).name(),
                      accent(palette, 0).name());

    // Clases de color_class() en render.rs
    style += QStringLiteral("span.comment { color: %1; } span.keyword { color: %2; } span.name { color: %3; }"
                            "span.string { color: %4; } span.constant { color: %5; }")
                 .arg(blend(palette.color(QPalette::Window), text, QuoteTextStrength).name(),
                      accent(palette, KeywordHueShift).name(),
                      accent(palette, NameHueShift).name(),
                      accent(palette, StringHueShift).name(),
                      accent(palette, ConstantHueShift).name());

    // Dentro de un título, la negrita y la cursiva conservan el color del título
    int level = 1;
    for (const QColor &color : headingColors(palette)) {
        style += QStringLiteral("h%1, h%1 strong, h%1 em { color: %2; }").arg(level).arg(color.name());
        ++level;
    }
    return style;
}

} // namespace theme
