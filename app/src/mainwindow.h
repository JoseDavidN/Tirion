// Ventana del visor.
#pragma once

#include <QMainWindow>

class QTextBrowser;

class MainWindow : public QMainWindow
{
    Q_OBJECT

public:
    explicit MainWindow(QWidget *parent = nullptr);

    void showDocument(const QString &path, const QString &html);

private:
    QTextBrowser *m_view;
};
