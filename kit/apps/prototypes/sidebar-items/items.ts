// Made-up sidebar items for the comparison of rows (T1593): conversations, notes and mail. Each
// list is what its app has to show; Today's and Standard's differ only in what is passed of it.
import type { ListItem } from "@rouge-kit/components";

export const CONVERSATIONS: readonly ListItem[] = [
  { id: "maya", title: "Maya Okafor", subtitle: "Looks good to me. Two small notes on the second page.", avatar: "MO", accessory: "4:39 PM" },
  { id: "theo", title: "Theo Lindqvist", subtitle: "The train is delayed again, so I'll be on the next one.", avatar: "TL", accessory: "4:28 PM", badge: 2, badgeLabel: "2 unread" },
  { id: "priya", title: "Priya Raman", subtitle: "Good luck today!", avatar: "PR", accessory: "Yesterday" },
  { id: "lucia", title: "Lucia Ferreira", subtitle: "It's the one on the corner, across from the bakery.", avatar: "LF", accessory: "Monday", badge: 12, badgeLabel: "12 unread" },
  { id: "jonah", title: "Jonah Becker", subtitle: "Talk soon.", avatar: "JB", accessory: "1/8/26" },
  { id: "sam", title: "Sam Whitaker", subtitle: "Can we move our call to tomorrow? Something came up.", avatar: "SW", accessory: "1/6/26" },
  { id: "noor", title: "Noor Haddad", subtitle: "I found the photos from the trip.", avatar: "NH", accessory: "1/2/26" },
];

// Notes, as the Notes app's canvas makes them up; `accessory` is the day each was changed.
export const NOTES: readonly ListItem[] = [
  { id: "book", title: "Reading list", subtitle: "Find a guide to the night sky and a history of local trails.", accessory: "4:12 PM" },
  { id: "kitchen", title: "Lemon dressing", subtitle: "One lemon, olive oil, a spoonful of mustard. Shake in a jar and add salt to taste.", accessory: "11:05 AM" },
  { id: "window", title: "Window garden", subtitle: "Plant basil and chives in the blue pots. Leave enough room for the mint.", accessory: "Yesterday" },
  { id: "train", title: "Saturday by the sea", subtitle: "Take the early train to the coast. Walk from the station to the lighthouse before lunch.", accessory: "Monday" },
  { id: "workshop", title: "Repair café", subtitle: "Sunday at the community hall. Bring the small toolbox and the blue tin of spare buttons.", accessory: "1/8/26" },
  { id: "roll", title: "Film to develop", subtitle: "Two rolls from the winter walk and one from the market.", accessory: "1/6/26" },
  { id: "empty", title: "Untitled", subtitle: "No additional text", accessory: "1/2/26" },
];

export const MAIL: readonly ListItem[] = [
  { id: "library", title: "City Library", subtitle: "Your hold is ready", detail: "The field guide you asked for is at the front desk until Friday.", accessory: "4:40 PM", badge: 1, badgeLabel: "1 unread" },
  { id: "ada", title: "Ada Fornell", subtitle: "Plans for the garden day", detail: "I drew up the beds. Could you look before we order the seeds?", accessory: "2:15 PM" },
  { id: "rail", title: "Coast Rail", subtitle: "Your tickets for Saturday", detail: "Two seats on the 7:52, returning on the 18:40 from the pier.", accessory: "Yesterday" },
  { id: "hall", title: "Community Hall", subtitle: "Volunteers for Sunday", detail: "We still need one person for the bicycle stand after lunch.", accessory: "Monday", badge: 3, badgeLabel: "3 unread" },
  { id: "eli", title: "Eli Marsh", subtitle: "Re: the photos", detail: "The one by the lighthouse is my favorite. Send a print?", accessory: "1/8/26" },
  { id: "club", title: "Night Sky Club", subtitle: "January meeting", detail: "Clear weather is forecast, so we meet on the hill at eight.", accessory: "1/6/26" },
  { id: "press", title: "Print Shop", subtitle: "Proof attached", detail: "Please confirm the colors and we will run the posters.", accessory: "1/2/26" },
];
