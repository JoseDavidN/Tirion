// Acceso a la lógica en Rust con tipos de Qt.
#pragma once

#include <QObject>
#include <QString>
#include <QStringList>

#include <expected>

struct TirionWatcher;

namespace core {

// HTML del documento o el mensaje de error para mostrar
std::expected<QString, QString> loadHtml(const QString &path);

// Marca o desmarca una tarea en el archivo y devuelve el HTML actualizado.
// Si el archivo ya no corresponde a shownHtml, no lo modifica
std::expected<QString, QString> toggleTask(const QString &path, const QString &shownHtml, int task);

// Posición, entre los títulos de un documento, de aquel al que lleva un enlace
// #section; -1 si no está
qsizetype findSection(const QStringList &headings, const QString &section);

// Vigila documentos en el disco
class Watcher : public QObject
{
    Q_OBJECT

public:
    explicit Watcher(QObject *parent = nullptr);
    ~Watcher() override;
    Q_DISABLE_COPY_MOVE(Watcher)

    bool add(const QString &path); // falso si no se puede vigilar
    void remove(const QString &path);

signals:
    void changed(); // alguno de los documentos; llega al hilo principal

private:
    TirionWatcher *m_watcher;
};

} // namespace core
