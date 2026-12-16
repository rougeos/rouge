// Every string the Tasks app shows, in one place (D75), in American English.
export const strings = {
  appName: "Tasks",
  tasks: "Tasks",
  search: "Search",
  show: "Show",
  all: "All",
  queued: "Queued",
  inProgress: "In Progress",
  done: "Done",
  /** The list's groups. */
  groups: {
    broken: "Needs Attention",
    waiting: "Waiting on You",
    "in-progress": "In Progress",
    queued: "Queued",
    done: "Done",
  },
  status: {
    queued: "Queued",
    "in-progress": "In Progress",
    done: "Done",
  },
  /** The toolbar's subtitle: how many tasks the folder has. */
  count: (n: number) => `${n} ${n === 1 ? "task" : "tasks"}`,
  /** A group's header, announced with its count. */
  groupLabel: (name: string, n: number) => `${name}, ${n} ${n === 1 ? "task" : "tasks"}`,
  blocked: "Blocked",
  owner: "Owner",
  area: "Area",
  created: "Created",
  updated: "Updated",
  parent: "Part of",
  file: "File",
  problem: "Problem",
  contents: "Contents",
  cannotRead: "This file cannot be read",
  noTasks: "No Tasks",
  noTasksDetail: "Task files in this folder show here as they are written.",
  noMatches: "No Matches",
  noSelection: "No Task Selected",
  justNow: "Just now",
  minutesAgo: (n: number) => `${n} min ago`,
  today: "Today",
  yesterday: "Yesterday",
  /** A row's accessible name: the title, then the facts the row draws. */
  rowLabel: (title: string, id: string, status: string, blocked: boolean, owner: string, area: string, when: string) =>
    `${title}, ${id}, ${status}${blocked ? ", blocked" : ""}, ${owner}, ${area}, ${when}`,
  brokenLabel: (file: string) => `${file}, cannot be read`,
  checked: "Done",
  unchecked: "Not done",
  details: "Details",
  folderLabel: (path: string) => `Showing ${path}`,
};
