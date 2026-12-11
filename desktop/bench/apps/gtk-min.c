/* Benchmark reference: a minimal GTK 4 app in C, one label and one button.
 * Build: gcc -O2 -o gtk-min gtk-min.c $(pkg-config --cflags --libs gtk4)
 * Run with GSK_RENDERER=cairo for the CPU renderer. The window asks for 800x600; the
 * benchmark's compositor rules fix the real size. */
#include <gtk/gtk.h>

static int clicks = 0;

static void on_clicked(GtkButton *button, gpointer user_data) {
  (void)user_data;
  char text[64];
  g_snprintf(text, sizeof text, "Clicked %d times", ++clicks);
  gtk_button_set_label(button, text);
}

static void activate(GtkApplication *app, gpointer user_data) {
  (void)user_data;
  GtkWidget *window = gtk_application_window_new(app);
  gtk_window_set_title(GTK_WINDOW(window), "bench-min");
  gtk_window_set_default_size(GTK_WINDOW(window), 800, 600);

  GtkWidget *box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 12);
  gtk_widget_set_margin_top(box, 24);
  gtk_widget_set_margin_start(box, 24);
  gtk_widget_set_halign(box, GTK_ALIGN_START);

  GtkWidget *label = gtk_label_new("Hello from GTK");
  GtkWidget *button = gtk_button_new_with_label("Clicked 0 times");
  g_signal_connect(button, "clicked", G_CALLBACK(on_clicked), NULL);

  gtk_box_append(GTK_BOX(box), label);
  gtk_box_append(GTK_BOX(box), button);
  gtk_window_set_child(GTK_WINDOW(window), box);
  gtk_window_present(GTK_WINDOW(window));
}

int main(int argc, char **argv) {
  /* NON_UNIQUE: every instance is its own process, as for the other candidates. */
  GtkApplication *app = gtk_application_new("org.example.BenchMin", G_APPLICATION_NON_UNIQUE);
  g_signal_connect(app, "activate", G_CALLBACK(activate), NULL);
  int status = g_application_run(G_APPLICATION(app), argc, argv);
  g_object_unref(app);
  return status;
}
