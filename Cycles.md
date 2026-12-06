## 0. Perplexity ##

As a senior developer I was given this repo with the task of refactoring code from the previous junior dev. In this case we have an application that takes jobs and dispatches workers to handle them, we have a maximum budget specified by the client, in this case 100 split between IO and CPU jobs, which require 10 and 35 points respectively to allocate. 

we must ensure that jobs are not allocated over budget and that we are able to handle multiple jobs at once. 

the code present handles some of these problems, however some modifications were needed to improve the efficiency of the solution 

## 1. Comprehension ##

As I observed in solutions.rs the main problems stemming from the previous developers code were as follows:

1) the FIFO system implimented with no way to bypass in case the first job was over budget 

2) the way that budget is allocated allows us to go over budget since we dispatch jobs before we allocate budget to them so we can go over budget on dispatch

3) The app was closing before all jobs were done, this is due to finishing all current jobs before new jobs could arrive, so while the producer wasn't finished we quit processing jobs

4) instead of using the available variables from the Client we hard coded the budget, fine if we keep the 100 budget but it would be better to utilize the variables given instead of hardcoding

5) in run_workers the lock is held by a single worker because the lock guard stays alive while completing a job. this causes one worker to prevent others from receiving work since it maintains the lock.

## 2. Engagement ##

To fix the issues present in the application I've implimented the following changes:

1) Instead of strict FIFO we instead utilize a system that scans the stack starting from first job and looking for one that will fit the current budget, this way we do not hang on jobs that go over budget. While this may cause high-cost jobs to be passed over multiple times it ensure we are not waiting on low cost jobs because of high cost ones.

2) instead of allocating in on_start we instead allocate budget in on_dispatch. this way we will not dispatch jobs we do not have budget for yet. 

3) changed the variables here, we only need to wait on E and Z, or more specifically, until the producer stops and the current queue is empty. if both are true then all jobs are completed and we can stop.

4) Instead of hard coding we import CPU_BUDGET from client::workload and use that as our max budget with the difference being obtained from c.cpu_reserved to determine our current available budget

5) to fix this issue I implimented a seperate loop so that workers recieve a job, then release the mutex before starting work, so that other workers are not prevented from taking jobs.

## 3. Discourse ##

After reaching out to some of my peers I was able to get a hold of Ana garcia to discuss our solutions 

She utilized a better method to analyze the program than I had, instead of only combing through the code to understand she utilized the built in tests to assess the various aspects of the codebase to fix, I neglected to do this before creating my solution and only cameback to fix issues after I created my initial commits. 

I can appreciate that her approach was very scientific in nature and its insightful to see how I might approach a project like this in the future.

Overall She came to similar conclusions to the issues I found, and implimented similar solutions such as the stop condition being changed to when the queue is empty and arrivals being closed, although unlike her I changed this as I didn't want to hang too long since theoretically I thought a 35 cost job for example could block for the duration of 3-4 10 cost jobs as depening on the available budget when a high cost job came first it could result in a longer time till that job has the budget available to be completed. In the end I find I could take a lot from her apporach to the project in future projects I migh take on.

she also gave me the following feedback: 

    Observations on teammate's Work: Based on the cycle write-up, we both focused on fixing the concurrency, budget, and shutdown problems. We made different choices for scheduling. I kept FIFO, while he chose First Fit so smaller jobs wouldn't have to wait behind larger ones. I also liked that he considered fairness and suggested aging as a possible improvement. My cycles focus more on showing test results and evidence, while his explain the design choices and what he learned along the way.

I also recevied a reply from Arly Garcia, who used a similar method to ana utilizing the tests to find where the problems where and then writing new tests to account for those issues in her fixes. she also identified the worker bottle-neck that stopped other workers from doing tasks, as well as the application stopping when it shouldn't and, the going over budget due to a miss-match in where the budget was allocated

Then I consulted Dominick Bush on his solution. He identified 4 problems, the lock issue causing only 1 worker to work, the budget being unaccounted for by the dispatcher, the program stopping before all jobs were done, and the FIFO scheduling.

to fix these issues he followed a similar approach to my solutions however he was more thorough in his research for the method of scheduling, rather than settling for best fit he tried the following:

    1. longest job first
    2. shortest job first
    3. first fit

While he did keep first fit I had not considered these alternate methods and in the future it might be worth considering not stopping at my first instinct and instead exploring additional solutions that may yield differing results.

Overall it seems we had a similar approach and was able to make these observations about my coding:

    Allan noticed some of the same problems I found in the original code.

    He mentioned that FIFO could cause jobs to wait just because the first job did not fit the available budget. He also noticed that the budget was being counted too late and that the program could stop before the producer finished.

    He also pointed out that we should use the variables provided by the client instead of hardcoding the budget.

    His approach was similar to mine because he also changed the scheduling and moved the budget reservation to `on_dispatch`.

## 4. Reflections ##

to begin with the project I had some trouble, initially it was quite overwhelming having a project handed off and I struggled to analyze what I was looking at. However after reviewing the code more piece by piece and consulting the read me and client document I was able to find some of the primary issues that held this project back. Though I'm unsure how I'd approach the FIFO issue, currently my code looks for best fit over strick FIFO, and while that makes it so we aren't hanging on high cost jobs it does mean we can pass over them multiple times. It would perhaps be more fair to impliment an age-limit on jobs so that we don't pass them over after x-amount of times. If I were to take a rough idea of how I'd approach it I'd impliment a following

the best combinations of our budget are as follows

6 10 cost jobs and 1 35 cost job fills the budget to 95 and leaves us with one worker waiting. 

3 10 cost jobs and 2 35 cost jobs fills the budget to 100 and leaves us with 3 workers waiting 

I believe other combinations result in  a large part of the budget being unused or not enough workers to fill the budget. 

we could impliment a system that accounts for the budget available and the current jobs being run with it seeking to create one of these optimal combinations or defaulting to best fit. I'm unsure how I'd impliment this solution as of right now but discussion with my peers made me realize I could do more than settle for my first instict which was best fit. 

For now this solution seems to work, I think that high cost jobs being passed over causes the solution to be slightly slower than baseline in some cases, I've ran the test comparison with baseline multiple times and come to different results from slight slower (around 4-5 percent slower in most cases) to much faster (between 50 and 20 percent faster in rare cases), I assume it has to do with the timing on us getting certain jobs. But from discussing with my peers it seems that this solution at least better reflects the baseline and is more inline with what the client invisioned as opposed to the initial state of the project left by the junior dev.

As an additional note after comparison with my peers I find I took what I might call a brute force method to fixing this codebase. Rather than using the tools at my disposal. In the future I could certainly utilize the tests already implimented instead to find problems and work backwards from there. This way I waste less time diagnosing the codebase through simply reading it and instead I can instantly get an Idea of what is wrong. I could also have afforded to try different methods beyond my first instinct. I passed over fifo because I thought hanging would cause us to slow down, but perhaps I should have tested FIFO and best fit over several iterations of data to determine which was better.