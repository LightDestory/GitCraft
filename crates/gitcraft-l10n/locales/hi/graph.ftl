graph-filter-branches-and-tags = फ़िल्टर शाखाएँ तथा टैग
graph-no-matching-branches-or-tags = कोई मेल खाती शाखाएँ या टैग नहीं.
graph-check-out = चेकआउट करें
graph-check-out-detached = अलग चेक आउट करें
graph-check-out-2 = { $name } जाँच करें
graph-preset-name = प्रीसेट नाम
graph-save-graph-preset = ग्राफ प्रीसेट सहेजें
graph-save-preset = प्रीसेट सहेजें
graph-a-graph-preset-already-uses-that = एक ग्राफ प्रीसेट पहले से ही उस नाम का उपयोग कर रहा है.
graph-the-checked-out-commit-is-outside = चेक-आउट कमिट लोड किए गए इतिहास से बाहर है।
graph-go-to-checked-out-commit = चेकआउट कमिट पर जाएँ

graph-column-width =
    { $column ->
        [refs] शाखा / टैग स्तम्भ चौड़ाई
        [graph] ग्राफ स्तम्भ की चौड़ाई
        [message] कमिट वर्णन स्तम्भ की चौड़ाई
        [author] लेखक स्तम्भ की चौड़ाई
        [date] कमिट तारीख़/ समय स्तम्भ चौड़ाई
        [sha] स्तम्भ की चौड़ाई
       *[changes] स्तम्भ चौड़ाई बदलें
    }

graph-drag-or-use-the-left-and = आकार बदलने के लिए ड्रैग करें, या लेफ्ट और राइट एरो कीज़ का उपयोग करें। रीसेट करने के लिए डबल-क्लिक करें या डिलीट दबाएँ।
graph-column-branch-tag = शाखा / टैग
graph-go-to-the-pinned-branch = पिन्ड शाखा पर जाएँ
graph-column-commit-message = कमिट संदेश
graph-column-settings = स्तम्भ विन्यास
graph-columns = स्तम्भ
graph-author = लेखक
graph-branch-tag = शाखा / टैग
graph-changes = परिवर्तन
graph-commit-date-time = तारीख़/ समय कमिट करें
graph-commit-description = कमिट वर्णन
graph-graph = ग्राफ
graph-sha = शा
graph-reset-column-widths = स्तम्भ चौड़ाई रीसेट करें
graph-reset-columns-to-default-layout = स्तम्भों को डिफ़ॉल्ट खाका में रीसेट करें
graph-reset-columns-to-compact-layout = स्तम्भों को कॉम्पैक्ट खाका में रीसेट करें
graph-customize-this-repository = इस भंडार को मनपसंद बनाएँ
graph-smart-branch-visibility-2 = स्मार्ट शाखा दृश्यता
graph-save-current-layout = वर्तमान खाका सहेजें…
graph-use-profile-defaults = प्रोफ़ाइल डिफ़ॉल्ट इस्तेमाल करें
graph-repository-graph-presets = भंडार ग्राफ पूर्व- सेट
graph-lazy-load-commits = ग्राफ में लाज़ी लोड कमिट
graph-show-commit-description-in-graph = ग्राफ में कमिट वर्णन दिखाएँ
graph-hidden-branches-tags = छुपी शाखाएँ/ टैग
graph-show = { $name } दिखाएँ
graph-show-all = सभी दिखाएँ
graph-column-author = लेखक
graph-column-commit-date-time = कमिट तिथि/ समय
graph-column-sha = शा
graph-column-changes = परिवर्तन
graph-clear-filters = फ़िल्टर साफ करें
graph-edit = संपादन
graph-committer-dates-through-utc = कमिटर तिथियाँ { $from } से { $through } UTC तक
graph-committer-date-from-utc = कमिटर की तारीख { $from } UTC से
graph-committer-date-through-utc = कमिटर की तारीख { $through } UTC तक
graph-filtered-history = फ़िल्टर किया गया इतिहास
graph-filtered-history-2 = फ़िल्टर किया गया इतिहास· { $detail }

graph-soloing-branches =
    { $count ->
        [one] { $count } ब्रांच को अलग करना: { $names }
       *[other] { $count } ब्रांच को अलग करना: { $names }
    }

graph-stop-soloing = सोलोइंग रोकें
graph-first-bad-commit = पहला खराब कमिट { $sha }
graph-bisect-in-progress-marked-testing = { $count } मार्कअप में प्रगति में · परीक्षण { $sha }
graph-reset-bisect = बाइनरी खोज समाप्त करें
graph-no-commits-yet-make-the-first = अभी तक कोई कमिट नहीं - दाएँ पहला बनाएँ.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = इतिहास लोड नहीं कर सका. फिर कोशिश करें
graph-load-more-commits = अधिक कमिट लोड करें
graph-loading-more-commits = अधिक कमिट लोड कर रहा है…
graph-browse-branches-and-tags-on-this = इस कमिट पर शाखाओं और टैग को ब्राउज़ करें
graph-search-branches-and-tags-on-this = इस कमिट पर शाखाएँ और टैग खोजें
graph-remote-branch = रिमोट शाखा: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $path } में वर्कट्री में { $count } अनकमीटेड परिवर्तन। खोलने के लिए क्लिक करें।
       *[other] { $path } में वर्कट्री में { $count } अनकमीटेड परिवर्तन। खोलने के लिए क्लिक करें।
    }

graph-file-count =
    { $count ->
        [one] { $count } फ़ाइल
       *[other] { $count } फ़ाइलें
    }

graph-search-commits-by-message-author-or = संदेश, लेखक या sha द्वारा कमिट ढूंढें
graph-previous-shift-enter = पिछला (Shift+Enter)
graph-next-enter = अगला (एंटर)
graph-close-esc = बंद करें (Esc)
graph-history-filters = इतिहास फ़िल्टर

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } लोड मैच
               *[other] { $count } लोड मैच
            }
       *[all]
            { $count ->
                [one] { $count } मैच
               *[other] { $count } मैच
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $count } लोड मैचों में से { $position }
       *[all] { $count } मैचों में से { $position }
    }

graph-searching-older-commits = पुराने कमिट्स खोजें…
graph-search-older-commits = पुराने कमिट ढूंढें
graph-could-not-load-older-commits = पुराने कमिट को लोड नहीं कर सका

graph-pull-request =
    { "" }
    पुल अनुरोध #{ $number }

graph-tag = टैग
graph-remote-branch-2 = रिमोट शाखा
graph-current-branch = वर्तमान शाखा
graph-local-branch = स्थानीय शाखा
graph-upstream-is-missing-locally-fetch-with = अपस्ट्रीम { $upstream } स्थानीय रूप से गायब है। प्रूनिंग के साथ फ़ेच करें या एक नया अपस्ट्रीम सेट करें।
graph-no-upstream-branch-configured = कोई अपस्ट्रीम शाखा कॉन्फ़िगर नहीं है.
graph-up-to-date-with-upstream = { $upstream } के लिए स्थानीय संदर्भ के साथ अद्यतित।

graph-ahead-of-upstream =
    { $count ->
        [one] { $upstream } के लिए स्थानीय संदर्भ से { $count } कमिट आगे।
       *[other] { $upstream } के लिए स्थानीय संदर्भ से { $count } कमिट आगे।
    }

graph-behind-upstream =
    { $count ->
        [one] { $upstream } के लिए लोकल रिफ़ से { $count } कमिट पीछे है।
       *[other] { $upstream } के लिए लोकल रिफ़ से { $count } कमिट पीछे है।
    }

graph-ahead-and-behind-upstream = { $upstream } के लिए लोकल रिफ़ से { $ahead } आगे और { $behind } पीछे है।
graph-merging-into = { $incoming } को { $current } में मिलाया जा रहा है
graph-rebasing-onto = { $incoming } को { $current } पर रीबेस किया जा रहा है
graph-merge-in-progress = मिलाएं प्रगति में
graph-rebase-in-progress = रीबेस प्रगति में

graph-operation-in-progress =
    { $state ->
        [cherry-picking] चेरी-पिक प्रगति पर है
        [reverting] रीवर्ट प्रगति पर है
        [applying-mailbox] पैच आयात प्रगति पर है
       *[other] Git ऑपरेशन प्रगति पर है
    }

graph-with-merge-conflicts = { $status } — मर्ज संघर्ष पाए गए
graph-abort-merge = मर्ज रद्द करें

graph-abort-operation =
    { $operation ->
        [cherry-pick] चेरी-पिक रद्द करें
        [revert] रीवर्ट रद्द करें
        [am] पैच आयात रद्द करें
       *[other] रीबेस रद्द करें
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] चेरी-पिक जारी रखें
        [revert] रीवर्ट जारी रखें
        [am] पैच आयात जारी रखें
       *[other] रीबेस जारी रखें
    }

graph-recovery = रिकवरी
graph-skip-commit = कमिट छोड़ें
graph-git-could-not-verify-the-merge = Git मर्ज सत्यापित नहीं कर सका। रिपॉज़िटरी को रीफ़्रेश करें और पुनः प्रयास करें।
graph-git-could-not-verify-the-operation = Git ऑपरेशन सत्यापित नहीं कर सका। रिपॉज़िटरी को रीफ़्रेश करें और पुनः प्रयास करें।
graph-git-will-try-to-restore-the = मर्ज से पहले इंडेक्स और वर्किंग ट्री को पुनर्स्थापित करने का प्रयास करेगा। बाद में वर्किंग चेंजेस की समीक्षा करें, खासकर यदि मर्ज स्थानीय संपादन से शुरू हुआ हो।
graph-git-will-return-the-branch-to = Git शाखा को उसके पूर्व-रिबेस टिप में वापस लाएगा. रिबेस के दौरान किए गए संपादन खो सकते हैं. किसी भी पुनः लागू ऑटोस्टैश के लिए कार्यशील परिवर्तनों की समीक्षा करें.
graph-git-will-stop-this-operation-and = Git इस ऑपरेशन को रोक देगा और अपनी शुरुआती स्थिति को पुनर्स्थापित करने का प्रयास करेगा। ऑपरेशन के दौरान किए गए कॉन्फ्लिक्ट समाधान खो सकते हैं।
graph-the-git-operation-changed-review-the = Git ऑपरेशन बदल गया है। रद्द करने से पहले वर्तमान स्थिति की समीक्षा करें।
