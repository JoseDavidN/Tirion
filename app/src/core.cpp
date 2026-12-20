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

const uint8_t *data(const QByteArray &bytes)
{
    return reinterpret_cast<const uint8_t *>(bytes.constData());
}

size_t size(const QByteArray &bytes)
{
    return static_cast<size_t>(bytes.size());
}

std::expected<QString, QString> result(TirionStatus status, const Text &text)
{
    if (status != TIRION_OK)
        return std::unexpected(text.toString());
    return text.toString();
}

} // namespace

std::expected<QString, QString> loadHtml(const QString &path)
{
    const QByteArray bytes = QFile::encodeName(path);
    Text text;
    const TirionStatus status = tirion_load_html(data(bytes), size(bytes), text.out());
    return result(status, text);
}

std::expected<QString, QString> toggleTask(const QString &path, const QString &shownHtml, int task)
{
    const QByteArray bytes = QFile::encodeName(path);
    const QByteArray shown = shownHtml.toUtf8();
    Text text;
    const TirionStatus status = tirion_toggle_task(data(bytes), size(bytes), data(shown),
                                                   size(shown), static_cast<size_t>(task),
                                                   text.out());
    return result(status, text);
}

qsizetype findSection(const QStringList &headings, const QString &section)
{
    const QByteArray texts = headings.join(u'\n').toUtf8();
    const QByteArray wanted = section.toUtf8();
    const size_t index = tirion_find_section(data(texts), size(texts), data(wanted), size(wanted));
    return index == SIZE_MAX ? -1 : static_cast<qsizetype>(index);
}

Watcher::Watcher(QObject *parent)
    : QObject(parent)
{
    const TirionCallback notify = [](void *context) {
        // Llega desde el hilo de Rust: se pasa al hilo de este objeto
        auto *self = static_cast<Watcher *>(context);
        QMetaObject::invokeMethod(self, &Watcher::changed, Qt::QueuedConnection);
    };
    m_watcher = tirion_watcher_new(notify, this);
}

Watcher::~Watcher()
{
    tirion_watcher_free(m_watcher);
}

bool Watcher::add(const QString &path)
{
    const QByteArray bytes = QFile::encodeName(path);
    return m_watcher && tirion_watcher_add(m_watcher, data(bytes), size(bytes)) == TIRION_OK;
}

void Watcher::remove(const QString &path)
{
    const QByteArray bytes = QFile::encodeName(path);
    if (m_watcher)
        tirion_watcher_remove(m_watcher, data(bytes), size(bytes));
}

} // namespace core
