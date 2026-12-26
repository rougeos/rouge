# A window of wxWidgets that says how far its content is, in its own points, ten times a second.
import sys, wx, wx.dataview as dv
kind = sys.argv[1]
app = wx.App(); f = wx.Frame(None, title="wx " + kind, size=(500, 420))
if kind == "window":     # wxScrolledWindow, as an app's own drawing is: a line is what the app says, here 10
    w = wx.ScrolledWindow(f); w.SetScrollRate(10, 10); w.SetVirtualSize((400, 60000)); w.Scroll(0, 2000); where = lambda: w.GetViewStart()[1] * 10
elif kind == "list":     # wxListCtrl: wxWidgets draws it
    w = wx.ListCtrl(f, style=wx.LC_REPORT); w.AppendColumn("a", width=300); [w.InsertItem(i, f"row {i}") for i in range(3000)]
    w.EnsureVisible(1500); where = lambda: w.GetTopItem() * w.GetItemRect(w.GetTopItem()).height
elif kind == "data":     # wxDataViewListCtrl: GTK's own tree view
    w = dv.DataViewListCtrl(f); w.AppendTextColumn("a", width=300); [w.AppendItem([f"row {i}"]) for i in range(3000)]
    w.EnsureVisible(w.RowToItem(1500)); where = lambda: -w.GetItemRect(w.RowToItem(0)).y
elif kind == "text":     # wxTextCtrl: GTK's own text view
    w = wx.TextCtrl(f, value="\n".join(f"line {i}" for i in range(3000)), style=wx.TE_MULTILINE); w.ShowPosition(w.GetLastPosition() // 2)
    where = lambda: -w.PositionToCoords(0).y if w.PositionToCoords(0) != wx.DefaultPosition else -1
t = wx.Timer(f); f.Bind(wx.EVT_TIMER, lambda e: print("at", where(), flush=True), t); t.Start(100)
print("wx", wx.version(), flush=True); f.Show(); app.MainLoop()
