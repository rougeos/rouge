/* What WirePlumber's scripts cannot do themselves, for rouge-microphone.lua
 * (T2299): speak with a service of this computer over its socket. It knows
 * nothing of answers or microphones, and holds nothing up: it waits in the
 * main loop alone.
 *
 *   call (path, seconds) -> number   opens a connection; 0 seconds: it stays
 *   say (number, text)               sends the text and a zero byte, in its
 *                                    turn, once connected
 *   heard (number, text)             signal: what came before a zero byte; "",
 *                                    once: it has ended
 *   leave (number)                   closes it; nothing more is heard
 */
#include <gio/gio.h>
#include <gio/gunixsocketaddress.h>
#include <string.h>
#include <wp/wp.h>

/* The longest message that is heard, and the most that waits to be sent. A
 * person's answers are 128 KiB at the most where they are kept, and longer with
 * every name written out. */
#define LONGEST (1024 * 1024)
/* Seconds in which the other side has to take some of what is sent. */
#define SEND_TIME 5

struct _RougeLocalCall
{
  WpPlugin parent;
  GHashTable *calls; /* number: Call */
  guint last;
};

G_DECLARE_FINAL_TYPE (RougeLocalCall, rouge_local_call, ROUGE, LOCAL_CALL, WpPlugin)
G_DEFINE_TYPE (RougeLocalCall, rouge_local_call, WP_TYPE_PLUGIN)

enum { CALL, SAY, LEAVE, HEARD, N_SIGNALS };
static guint signals[N_SIGNALS];

/* One connection. The plugin's table holds it until it ended or was left, and
 * so does what still waits for it. */
typedef struct
{
  RougeLocalCall *plugin; /* NULL: it is over, nobody hears of it */
  guint number;
  guint timer;
  GCancellable *stop;
  GSocketConnection *connection;
  GByteArray *to_say; /* waits for what goes out now */
  GByteArray *going; /* from `gone` on it is still to be sent */
  gsize gone;
  guint going_timer; /* there while something goes out */
  gboolean is_too_much; /* some of it is missing: nothing more is sent */
  GByteArray *said;
  guint8 piece[4096];
} Call;

static void
call_clear (gpointer data)
{
  Call *c = data;
  g_clear_object (&c->connection);
  g_clear_object (&c->stop);
  g_byte_array_unref (c->to_say);
  g_byte_array_unref (c->going);
  g_byte_array_unref (c->said);
}

static void
call_unref (gpointer data)
{
  g_rc_box_release_full (data, call_clear);
}

/* The table lets go of it: what waits is stopped, and the other side sees at
 * once that nobody is there. */
static void
call_over (gpointer data)
{
  Call *c = data;
  c->plugin = NULL;
  g_clear_handle_id (&c->timer, g_source_remove);
  g_clear_handle_id (&c->going_timer, g_source_remove);
  g_cancellable_cancel (c->stop);
  if (c->connection)
    g_socket_shutdown (g_socket_connection_get_socket (c->connection), TRUE, TRUE, NULL);
  call_unref (c);
}

static void
call_ended (Call *c)
{
  if (c->plugin) {
    g_autoptr (RougeLocalCall) self = g_object_ref (c->plugin);
    guint number = c->number;
    g_hash_table_remove (self->calls, GUINT_TO_POINTER (number));
    g_signal_emit (self, signals[HEARD], 0, number, "");
  }
}

static gboolean
on_time (gpointer data)
{
  Call *c = data;
  c->timer = 0;
  call_ended (c);
  return G_SOURCE_REMOVE;
}

static gboolean
on_going_time (gpointer data)
{
  Call *c = data;
  c->going_timer = 0;
  call_ended (c);
  return G_SOURCE_REMOVE;
}

static void on_sent (GObject *stream, GAsyncResult *result, gpointer data);

/* Sends the next of what waits, unless something goes out already. */
static void
call_send (Call *c)
{
  if (c->going_timer || !c->connection || !c->plugin)
    return;
  if (c->gone == c->going->len) {
    g_byte_array_set_size (c->going, 0);
    c->gone = 0;
    GByteArray *next = c->to_say;
    c->to_say = c->going;
    c->going = next;
  }
  if (c->going->len == 0)
    return;
  c->going_timer = g_timeout_add_seconds (SEND_TIME, on_going_time, c);
  g_output_stream_write_async (g_io_stream_get_output_stream (G_IO_STREAM (c->connection)),
      c->going->data + c->gone, c->going->len - c->gone, G_PRIORITY_DEFAULT, c->stop,
      on_sent, g_rc_box_acquire (c));
}

static void
on_sent (GObject *stream, GAsyncResult *result, gpointer data)
{
  Call *c = data;
  gssize n = g_output_stream_write_finish (G_OUTPUT_STREAM (stream), result, NULL);

  g_clear_handle_id (&c->going_timer, g_source_remove);
  if (n > 0) {
    c->gone += n;
    call_send (c);
  }
  /* Otherwise the reading sees the end too, and says so. */
  call_unref (c);
}

/* Hands over each message that is whole. FALSE: one is too long. */
static gboolean
call_heard (Call *c, const guint8 *piece, gsize n)
{
  while (n > 0 && c->plugin) {
    const guint8 *end = memchr (piece, 0, n);
    gsize length = end ? (gsize) (end - piece) : n;
    if (c->said->len + length > LONGEST)
      return FALSE;
    g_byte_array_append (c->said, piece, length);
    if (!end)
      break;
    /* An empty one says nothing. */
    if (c->said->len > 0) {
      g_autoptr (RougeLocalCall) self = g_object_ref (c->plugin);
      g_autofree gchar *text = g_utf8_make_valid ((const gchar *) c->said->data, c->said->len);
      g_byte_array_set_size (c->said, 0);
      g_signal_emit (self, signals[HEARD], 0, c->number, text);
    }
    piece += length + 1;
    n -= length + 1;
  }
  return TRUE;
}

static void
on_read (GObject *stream, GAsyncResult *result, gpointer data)
{
  Call *c = data;
  gssize n = g_input_stream_read_finish (G_INPUT_STREAM (stream), result, NULL);

  if (n > 0 && call_heard (c, c->piece, n) && c->plugin) {
    g_input_stream_read_async (G_INPUT_STREAM (stream), c->piece, sizeof c->piece,
        G_PRIORITY_DEFAULT, c->stop, on_read, c);
  } else {
    call_ended (c);
    call_unref (c);
  }
}

static void
on_connected (GObject *client, GAsyncResult *result, gpointer data)
{
  Call *c = data;
  c->connection = g_socket_client_connect_finish (G_SOCKET_CLIENT (client), result, NULL);
  if (c->connection && c->plugin && !c->is_too_much) {
    call_send (c);
    g_input_stream_read_async (g_io_stream_get_input_stream (G_IO_STREAM (c->connection)),
        c->piece, sizeof c->piece, G_PRIORITY_DEFAULT, c->stop, on_read, c);
  } else {
    call_ended (c);
    call_unref (c);
  }
}

static guint
rouge_local_call_call (RougeLocalCall *self, const gchar *path, guint seconds)
{
  g_autoptr (GSocketClient) client = g_socket_client_new ();
  g_autoptr (GSocketAddress) address = g_unix_socket_address_new (path);
  Call *c = g_rc_box_new0 (Call);

  c->plugin = self;
  c->number = ++self->last;
  c->stop = g_cancellable_new ();
  c->to_say = g_byte_array_new ();
  c->going = g_byte_array_new ();
  c->said = g_byte_array_new ();
  if (seconds)
    c->timer = g_timeout_add_seconds (seconds, on_time, c);
  g_hash_table_insert (self->calls, GUINT_TO_POINTER (c->number), c);
  g_socket_client_connect_async (client, G_SOCKET_CONNECTABLE (address), c->stop,
      on_connected, g_rc_box_acquire (c));
  return c->number;
}

static void
rouge_local_call_say (RougeLocalCall *self, guint number, const gchar *text)
{
  Call *c = g_hash_table_lookup (self->calls, GUINT_TO_POINTER (number));
  /* A program chose its name, and a script may have cut it inside a letter. */
  g_autofree gchar *valid = g_utf8_make_valid (text, -1);
  gsize length = strlen (valid) + 1;

  if (!c || c->is_too_much)
    return;
  /* What cannot be said whole ends the call: the other side is to begin anew. */
  c->is_too_much = c->to_say->len + (c->going->len - c->gone) + length > LONGEST;
  if (!c->is_too_much) {
    g_byte_array_append (c->to_say, (const guint8 *) valid, length);
    call_send (c);
  } else if (c->connection) {
    /* The reading sees the end, and says so. */
    g_socket_shutdown (g_socket_connection_get_socket (c->connection), TRUE, TRUE, NULL);
  }
}

static void
rouge_local_call_leave (RougeLocalCall *self, guint number)
{
  g_hash_table_remove (self->calls, GUINT_TO_POINTER (number));
}

static void
rouge_local_call_init (RougeLocalCall *self)
{
  self->calls = g_hash_table_new_full (NULL, NULL, NULL, call_over);
}

static void
rouge_local_call_enable (WpPlugin *plugin, WpTransition *transition)
{
  wp_object_update_features (WP_OBJECT (plugin), WP_PLUGIN_FEATURE_ENABLED, 0);
}

static void
rouge_local_call_disable (WpPlugin *plugin)
{
  g_hash_table_remove_all (ROUGE_LOCAL_CALL (plugin)->calls);
}

static void
rouge_local_call_finalize (GObject *object)
{
  g_hash_table_unref (ROUGE_LOCAL_CALL (object)->calls);
  G_OBJECT_CLASS (rouge_local_call_parent_class)->finalize (object);
}

static void
rouge_local_call_class_init (RougeLocalCallClass *klass)
{
  GType type = G_TYPE_FROM_CLASS (klass);
  GSignalFlags action = G_SIGNAL_RUN_LAST | G_SIGNAL_ACTION;

  G_OBJECT_CLASS (klass)->finalize = rouge_local_call_finalize;
  WP_PLUGIN_CLASS (klass)->enable = rouge_local_call_enable;
  WP_PLUGIN_CLASS (klass)->disable = rouge_local_call_disable;

  signals[CALL] = g_signal_new_class_handler ("call", type, action,
      G_CALLBACK (rouge_local_call_call), NULL, NULL, NULL, G_TYPE_UINT, 2, G_TYPE_STRING, G_TYPE_UINT);
  signals[SAY] = g_signal_new_class_handler ("say", type, action,
      G_CALLBACK (rouge_local_call_say), NULL, NULL, NULL, G_TYPE_NONE, 2, G_TYPE_UINT, G_TYPE_STRING);
  signals[LEAVE] = g_signal_new_class_handler ("leave", type, action,
      G_CALLBACK (rouge_local_call_leave), NULL, NULL, NULL, G_TYPE_NONE, 1, G_TYPE_UINT);
  signals[HEARD] = g_signal_new ("heard", type, G_SIGNAL_RUN_LAST, 0,
      NULL, NULL, NULL, G_TYPE_NONE, 2, G_TYPE_UINT, G_TYPE_STRING);
}

WP_PLUGIN_EXPORT GObject *
wireplumber__module_init (WpCore *core, WpSpaJson *args, GError **error)
{
  return G_OBJECT (g_object_new (rouge_local_call_get_type (),
      "name", "rouge-local-call", "core", core, NULL));
}
