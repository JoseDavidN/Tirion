// Barra de búsqueda. Solo recoge lo que pide el usuario: busca DocumentView.
#pragma once

#include <QFrame>

class QLabel;
class QLineEdit;

class SearchBar : public QFrame
{
    Q_OBJECT

public:
    explicit SearchBar(QWidget *parent = nullptr);

    QString text() const;
    void open(); // la muestra y deja el texto anterior seleccionado
    void setResult(const QString &result);

signals:
    void textChanged(const QString &text);
    void stepRequested(int step);
    void closed();

private:
    void close();

    QLineEdit *m_text;
    QLabel *m_result;
};
