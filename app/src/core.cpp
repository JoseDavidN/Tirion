#include "core.h"

#include "tirion.h"

#include <QFile>

namespace core {

namespace {

// Dueño de un texto de Rust: lo libera al salir del ámbito
class Text
{
public:
    Text() = default;
    ~Text() { tirion_text_free(m_text); }
    Q_DISABLE_COPY_MOVE(Text)

    TirionText *out() { return &m_text; }
    QString toString() const
    {
        return QString::fromUtf8(reinterpret_cast<const char *>(m_text.data),
                                 static_cast<qsizetype>(m_text.len));
    }

private:
    TirionText m_text{};
};

} // namespace

std::expected<QString, QString> loadHtml(const QString &path)
{
    const QByteArray bytes = QFile::encodeName(path);
    Text text;
    const TirionStatus status = tirion_load_html(
        reinterpret_cast<const uint8_t *>(bytes.constData()),
        static_cast<size_t>(bytes.size()), text.out());
    if (status != TIRION_OK)
        return std::unexpected(text.toString());
    return text.toString();
}

} // namespace core
