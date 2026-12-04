import { storeAction } from "../browser/store";

const placeTabs = storeAction("placeTabs");
export const dropTabs = storeAction("dropTabs");
const pinTabs = storeAction("pinTabs");
const cleanUpTabs = storeAction("cleanUpTabs");
export const returnToPinnedUrl = storeAction("returnToPinnedUrl");
const restoreCleaned = storeAction("restoreCleaned");
const setSelection = storeAction("setSelection");
const closeAbandonedNewTabs = storeAction("closeAbandonedNewTabs");
